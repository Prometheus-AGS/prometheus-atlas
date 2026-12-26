import fs from 'node:fs';
import path from 'node:path';
const base=path.resolve('build');
const routes=['','docs','docs/theory','docs/architecture','docs/catalog-model','docs/planning','docs/quickstart','docs/api','docs/operations','docs/verification','docs/roadmap'];
for(const route of routes) {
  const f=path.join(base,route,'index.html');
  if(!fs.existsSync(f)||!fs.readFileSync(f,'utf8').includes('Prometheus Atlas')) throw Error('Missing route: '+route);
}
function walk(dir){
 for(const x of fs.readdirSync(dir,{withFileTypes:true})){
  const p=path.join(dir,x.name);
  if(x.isDirectory()) walk(p);
  else if(/\.(?:html|json|svg|txt|xml)$/.test(x.name)){
    const t=fs.readFileSync(p,'utf8');
    if(/\/Users\/[A-Za-z0-9._-]+\/|\/Volumes\/[A-Za-z0-9._-]+\/|\.prometheus\/|\.kbd-orchestrator\/|BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY/.test(t))throw Error('Private content in built file: '+path.relative(base,p));
  }
 }
}
walk(base);
if(!fs.readdirSync(base).some(n=>n.includes('search-index'))) throw Error('Missing local search index');
console.log('All '+routes.length+' routes, local search and publication privacy checks passed.');
