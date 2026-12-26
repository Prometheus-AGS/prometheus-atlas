import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const dirs = ['../docs/public', 'src', 'static'];
const prohibited = [
  /\/Users\/[A-Za-z0-9._-]+\//,
  /\/Volumes\/[A-Za-z0-9._-]+\//,
  /BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY/,
  /\.prometheus\//,
  /\.kbd-orchestrator\//,
  /(?:api[_-]?key|client[_-]?secret|password)\s*[:=]\s*["'][^"']+/i,
  /(?:AKIA[0-9A-Z]{16}|gh[pousr]_[0-9A-Za-z]{20,})/,
];
function walk(dir) {
  for (const item of fs.readdirSync(dir,{withFileTypes:true})) {
    const p=path.join(dir,item.name);
    if(item.isSymbolicLink()) throw Error('Symlink in publication source: '+item.name);
    if(item.isDirectory()) walk(p);
    else if(/\.(?:md|mdx|js|jsx|ts|tsx|json|ya?ml|css|svg|html)$/.test(item.name)){
      const content=fs.readFileSync(p,'utf8');
      for(const rule of prohibited) if(rule.test(content)) throw Error('Prohibited private material in '+path.relative(root,p)+': '+rule);
    }
  }
}
for(const d of dirs) walk(path.resolve(root,d));
console.log('Public documentation source checks passed.');
