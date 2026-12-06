// Characterization calls the byte-identical original from an owned fixture root.
import {createRequire} from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const require = createRequire(import.meta.url);
const Original = require('./source/scripts/extract-jargon.cjs');

export function parse(md) { return Original.parse(md); }
export function mergeEntries(entries) { return Original.mergeEntries(entries); }
export function buildOutput(options) { return Original.buildOutput(options); }
export function buildBrowserBundle(output) { return Original.buildBrowserBundle(output); }

// JSON-safe effect facade supplements the callback-based original source tests.
export function runExtractCase(input) {
  const writes = [], events = [];
  let stdout = '', stderr = '', result;
  let options = {...input, writeFile(filePath, text, encoding) {
    writeEffect(input,writes,events,filePath,text,encoding);
  }, stdout:{write(text) { events.push(['stdout',text]); stdout += text; }},
  stderr:{write(text) { events.push(['stderr',text]); stderr += text; }}};
  try { result = Original.syncJargonDictionary(options); }
  catch (error) { return {error:String(error),stdout,stderr,writes,events}; }
  return {result,stdout,stderr,writes,events};
}

// Kept outside the export: this mock write error is caught by runExtractCase,
// whereas the analyzer labels a throw nested in the export as an API failure.
function writeEffect(input,writes,events,filePath,text,encoding) {
  events.push(['write',filePath,encoding]);
  if (input.writeErrorAt === writes.length + 1) throw new Error(input.writeError || '쓰기 실패 😀');
  writes.push({filePath,contents:text,encoding});
}

function snapshot(root) {
  return Object.fromEntries(['principles.md','jargon-dictionary.json','jargon-dictionary.js'].map(name => {
    const file=path.join(root,name);
    let data;
    try {
      const stat=fs.lstatSync(file);
      data=stat.isSymbolicLink()?{kind:'symlink',target:fs.readlinkSync(file)}:
        stat.isDirectory()?{kind:'directory'}:{kind:'file'};
      if (!stat.isDirectory()) {
        try { data.base64=fs.readFileSync(file).toString('base64'); } catch {}
      }
    } catch { data={kind:'missing'}; }
    return [name,data];
  }));
}

// Actual original main with real filesystem reads/writes, restricted to owned fixtures.
export function runExtractFileCase(input) {
  const here=path.dirname(fileURLToPath(import.meta.url));
  if (!input || typeof input.root!=='string' || !input.root.startsWith(path.join(here,'file-cases')+path.sep))
    throw new TypeError('root must be an owned extractor fixture');
  const root=input.root;
  fs.rmSync(root,{recursive:true,force:true});
  fs.mkdirSync(path.join(root,'scripts'),{recursive:true});
  const script=path.join(root,'scripts/extract-jargon.cjs');
  fs.copyFileSync(path.join(here,'source/scripts/extract-jargon.cjs'),script);
  for (const [name,data] of Object.entries(input.files || {})) {
    const file=path.join(root,name);
    fs.mkdirSync(path.dirname(file),{recursive:true});
    if(data.kind==='directory')fs.mkdirSync(file,{recursive:true});
    else if(data.kind==='symlink')fs.symlinkSync(data.target,file);
    else fs.writeFileSync(file,data.base64===undefined?data.text:Buffer.from(data.base64,'base64'));
  }
  delete require.cache[require.resolve(script)];
  const original=require(script), before=snapshot(root), runs=[];
  for(const args of input.runs || [[]]) {
    let stdout='',stderr='',status=0,error;
    const writes=[];
    const savedOut=process.stdout.write,savedErr=process.stderr.write,savedWrite=fs.writeFileSync;
    process.stdout.write=function(text) {stdout+=text;return true;};
    process.stderr.write=function(text) {stderr+=text;return true;};
    fs.writeFileSync=function(filePath,contents,encoding) {
      writes.push({filePath,contents,encoding});
      return savedWrite(filePath,contents,encoding);
    };
    try { status=original.main(args); }
    catch(e) {status=1;error=String(e);}
    finally {process.stdout.write=savedOut;process.stderr.write=savedErr;fs.writeFileSync=savedWrite;}
    runs.push({stdout,stderr,status,...(error===undefined?{}:{error}),writes,files:snapshot(root)});
  }
  return {before,runs};
}

export default {...Original,parse,mergeEntries,buildOutput,buildBrowserBundle};
