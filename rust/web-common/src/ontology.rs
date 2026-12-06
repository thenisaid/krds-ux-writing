use crate::{dom::*, shared};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{AbortController, Element, KeyboardEvent, RequestInit, Response};

const CONTEXT: &str = include_str!("../assets/ontology-context.asset");
#[derive(Default)]
struct Lines {
    buffer: String,
}
impl Lines {
    fn push(&mut self, fragment: &str) -> Vec<String> {
        self.buffer.push_str(fragment);
        let Some(last) = self.buffer.rfind('\n') else {
            return vec![];
        };
        let lines = self.buffer[..last].split('\n').map(str::to_owned).collect();
        self.buffer = self.buffer[last + 1..].into();
        lines
    }
}
#[derive(Clone)]
struct Ontology {
    question: Element,
    ask: Element,
    card: Element,
    result: Element,
    status: Element,
    mode: Rc<RefCell<JsValue>>,
    abort: Rc<RefCell<Option<AbortController>>>,
    base: String,
}
impl Ontology {
    fn count(&self) {
        let value = get(self.question.as_ref(), "value");
        let length = value.unchecked_ref::<js_sys::JsString>().length();
        set_text(id("charCount").as_ref(), &format!("{length}자"));
    }
    fn error_status(&self, message: &str) {
        self.status.set_inner_html(&format!(
            "<div class=\"dot\" style=\"background:#ef4444\"></div> {message}"
        ));
    }
    fn completed(&self) {
        self.status
            .set_inner_html("<div class=\"dot\"></div> 답변 완료");
    }
    fn ask(&self) -> Result {
        let question = call(&get(self.question.as_ref(), "value"), "trim", &[])?;
        if !question.is_truthy() {
            return focus(&self.question, false);
        }
        if let Some(controller) = &*self.abort.borrow() {
            controller.abort();
        }
        let abort = AbortController::new()?;
        *self.abort.borrow_mut() = Some(abort.clone());
        disabled(&self.ask, true)?;
        class(&self.card, "visible", true)?;
        set_text(Some(&self.result), "");
        self.status
            .set_inner_html("<div class=\"dot loading\"></div> AI가 온톨로지를 분석하는 중...");
        let controller = self.clone();
        let timeout = later(15000, move || {
            if let Some(abort) = &*controller.abort.borrow() {
                abort.abort();
            }
            controller.error_status("응답 시간 초과 (15초). 다시 시도해 주세요.");
            disabled(&controller.ask, false)
        })?;
        let payload = object();
        put(&payload, "agencyName", &"KRDS 온톨로지".into())?;
        put(&payload, "agencyType", &"중앙행정기관".into())?;
        put(&payload, "mode", &"guide-draft".into())?;
        let prefix = call(
            &"[온톨로지 질문 모드: ".into(),
            "concat",
            &[
                self.mode.borrow().clone(),
                "]\n질문: ".into(),
                question,
                "\n\n".into(),
                CONTEXT.into(),
            ],
        )?;
        put(&payload, "samples", &arr([prefix]))?;
        put(&payload,"taskBrief",&"온톨로지 데이터를 기반으로 질문에 정확히 답변해 주세요. 마크다운 표와 구체적 숫자를 활용하세요.".into())?;
        let options = RequestInit::new();
        options.set_method("POST");
        options.set_body(&js_sys::JSON::stringify(&payload)?.into());
        options.set_signal(Some(&abort.signal()));
        let headers = object();
        put(&headers, "Content-Type", &"application/json".into())?;
        options.set_headers(&headers);
        let controller = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result = controller.receive(options, timeout).await;
            if let Err(error) = result {
                window().map(|w| w.clear_timeout_with_handle(timeout)).ok();
                if string_or_empty(&get(&error, "name")) == "AbortError" {
                    return;
                }
                let offline =
                    get(&get(&js_sys::global(), "navigator"), "onLine").as_bool() == Some(false);
                controller.error_status(if offline {
                    "오프라인 상태 — 인터넷 연결을 확인해 주세요."
                } else {
                    "연결 오류. 다시 시도해 주세요."
                });
            }
            if let Err(error) = disabled(&controller.ask, false) {
                wasm_bindgen::throw_val(error);
            }
        });
        Ok(())
    }
    async fn receive(&self, options: RequestInit, timeout: i32) -> Result {
        let response: Response = wasm_bindgen_futures::JsFuture::from(
            window()?.fetch_with_str_and_init(&format!("{}/api/generate", self.base), &options),
        )
        .await?
        .dyn_into()?;
        window()?.clear_timeout_with_handle(timeout);
        if !response.ok() {
            self.error_status(&if response.status() == 429 {
                "AI 요청 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.".into()
            } else {
                format!("서버 오류 ({}). 다시 시도해 주세요.", response.status())
            });
            return Ok(());
        }
        let body = get(response.as_ref(), "body");
        let reader = call(&body, "getReader", &[])?;
        let decoder = web_sys::TextDecoder::new()?;
        let mut lines = Lines::default();
        let mut accumulated: JsValue = "".into();
        loop {
            let frame = call(&reader, "read", &[])?;
            let frame = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::from(frame)).await?;
            if get(&frame, "done").as_bool() == Some(true) {
                break;
            }
            let options = object();
            put(&options, "stream", &true.into())?;
            let decoded = call(decoder.as_ref(), "decode", &[get(&frame, "value"), options])?;
            for line in lines.push(&js_string(&decoded)) {
                let trimmed = js_trim(&line);
                let Some(json) = trimmed.strip_prefix("data:") else {
                    continue;
                };
                let json = js_trim(json);
                if json.is_empty() || json == "[DONE]" {
                    continue;
                }
                let Ok(event) = parse(&json) else {
                    continue;
                };
                match get(&event, "type").as_string().as_deref() {
                    Some("chunk") => {
                        accumulated = call(&accumulated, "concat", &[get(&event, "text")])?;
                        put(
                            self.result.as_ref(),
                            "textContent",
                            &call(&accumulated, "concat", &["▋".into()])?,
                        )?;
                    }
                    Some("done") => {
                        put(self.result.as_ref(), "textContent", &accumulated)?;
                        self.completed();
                    }
                    Some("error") => self.error_status("AI 처리 오류"),
                    _ => {}
                }
            }
        }
        if accumulated.is_truthy() {
            put(self.result.as_ref(), "textContent", &accumulated)?;
        }
        if !text(&self.status).contains("완료") {
            self.completed();
        }
        Ok(())
    }
}
pub fn init() -> Result {
    shared::bootstrap_theme(true)?;
    let (Some(question), Some(ask), Some(card), Some(result), Some(status)) = (
        id("question"),
        id("askBtn"),
        id("resultCard"),
        id("resultText"),
        id("status"),
    ) else {
        return Ok(());
    };
    let base = string_or_empty(&get(
        &get(window()?.as_ref(), "KRDSBasePath"),
        "siteRootPath",
    ));
    let ontology = Ontology {
        question,
        ask,
        card,
        result,
        status,
        base,
        mode: Rc::new(RefCell::new("ontology-query".into())),
        abort: Rc::new(RefCell::new(None)),
    };
    let chips = all(".chip[data-mode]");
    for chip in &chips {
        let buttons = chips.clone();
        let element = chip.clone();
        let controller = ontology.clone();
        on(chip.as_ref(), "click", move |_| {
            for button in &buttons {
                class(button, "active", false)?;
            }
            class(&element, "active", true)?;
            *controller.mode.borrow_mut() = get(&get(element.as_ref(), "dataset"), "mode");
            Ok(())
        })?;
    }
    for example in all(".example") {
        let controller = ontology.clone();
        let element = example.clone();
        on(example.as_ref(), "click", move |_| {
            put(
                controller.question.as_ref(),
                "value",
                &call(&get(element.as_ref(), "textContent"), "trim", &[])?,
            )?;
            controller.count();
            Ok(())
        })?;
    }
    let controller = ontology.clone();
    on(ontology.question.as_ref(), "input", move |_| {
        controller.count();
        Ok(())
    })?;
    if let Some(clear) = id("clearBtn") {
        let controller = ontology.clone();
        on(clear.as_ref(), "click", move |_| {
            set_value(&controller.question, "")?;
            controller.count();
            class(&controller.card, "visible", false)?;
            if let Some(abort) = &*controller.abort.borrow() {
                abort.abort();
            }
            Ok(())
        })?;
    }
    let controller = ontology.clone();
    on(ontology.ask.as_ref(), "click", move |_| controller.ask())?;
    let controller = ontology.clone();
    on(ontology.question.as_ref(), "keydown", move |event| {
        if event
            .dyn_ref::<KeyboardEvent>()
            .is_some_and(|key| key.key() == "Enter" && (key.ctrl_key() || key.meta_key()))
        {
            controller.ask()?;
        }
        Ok(())
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming_preserves_order_and_leaves_unterminated_data_unprocessed() {
        let mut lines = Lines::default();
        assert!(
            lines
                .push("data: {\"type\":\"chunk\",\"text\":\"한")
                .is_empty()
        );
        assert_eq!(
            lines.push("국😀\"}\ndata: [DONE]\npartial"),
            vec![
                "data: {\"type\":\"chunk\",\"text\":\"한국😀\"}",
                "data: [DONE]"
            ]
        );
        assert_eq!(lines.buffer, "partial");
    }
}
