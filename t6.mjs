// 다른 zod 인스턴스로 만든 스키마를 react-lang 에 넘겨도 되는지 확인
import { createRequire } from 'node:module';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const probeZodPath = '/workspace/work/openui-probe/node_modules/zod';
const probeZod = await import(pathToFileURL(path.join(probeZodPath, 'index.js')).href).then((m) => m).catch(async () => {
  const require = createRequire(import.meta.url);
  return { z: require(probeZodPath).z };
});

import { defineComponent, createLibrary, createParser } from '@openuidev/react-lang';
import { z as repoZod } from 'zod/v4';

const foreignZ = probeZod.z || probeZod.default;
console.log('same instance?', repoZod === foreignZ);

const Page = defineComponent({
  name: 'P',
  props: foreignZ.object({ children: foreignZ.array(foreignZ.any()), title: foreignZ.string().optional() }),
  description: 'x',
  component: () => null,
});

try {
  const lib = createLibrary({ components: [Page], root: 'P' });
  const parser = createParser(lib.toJSONSchema(), lib.root);
  const result = parser.parse('root = P([a], "제목")\na = P([], "내부")');
  console.log('parse ok:', result.root && result.root.typeName, 'errors:', result.meta.errors.length);
  console.log('schema:', JSON.stringify(lib.toJSONSchema().$defs.P).slice(0, 200));
} catch (e) {
  console.log('FAILED:', e.message);
}
