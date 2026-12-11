// Only the original shell recording uses this local Git sink.
const fs = require('node:fs');
const input = JSON.parse(fs.readFileSync(process.env.CI_CASE_FILE, 'utf8'));
const argv = process.argv.slice(2);
if (argv[0] === 'rev-parse') process.exit(input.baseValid === false ? 1 : 0);
if (argv.includes('diff')) {
  for (const [newPath, oldPath] of Object.entries(input.renames || {})) process.stdout.write('R100\t' + oldPath + '\t' + newPath + '\n');
} else if (argv[0] === 'ls-tree') {
  const file = argv.at(-1);
  if (Object.hasOwn(input.baseFiles || {}, file)) process.stdout.write(file + '\n');
} else if (argv[0] === 'show') {
  const file = argv[1].slice(argv[1].indexOf(':') + 1);
  if (!Object.hasOwn(input.baseFiles || {}, file) || input.gitShowError) process.exit(128);
  process.stdout.write(input.baseFiles[file]);
}
