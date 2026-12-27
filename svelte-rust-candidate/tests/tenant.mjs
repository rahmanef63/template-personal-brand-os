// Run from the checked-out candidate root. --baseline uses the previous
// local server and records its behavior on disposable synthetic tenants.
import {chromium,expect} from '@playwright/test';
import {AxeBuilder} from '@axe-core/playwright';
import assert from 'node:assert/strict';
import {resolve,join} from 'node:path';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {pathToFileURL} from 'node:url';
const {start}=await import(pathToFileURL(resolve('scripts/local.mjs')));
const scope=JSON.parse(await readFile('src/lib/scopes.json','utf8'));
const baseline=process.argv.includes('--baseline'), name=baseline?'baseline':'candidate';
const dir=process.env.EVIDENCE||'evidence';await mkdir(dir,{recursive:true});
const report={name,audits:[],profiles:[],shots:[],errors:[],external:[]};
const hash=x=>createHash('sha256').update(x).digest('hex');
const instances=[];
let browser;
async function server(tenant) {
 const app=await start(tenant);instances.push(app);
 const ctx=await browser.newContext({locale:'id-ID',hasTouch:true,serviceWorkers:'block',viewport:{width:390,height:844}});
 await ctx.route('**/*',r=>{if(new URL(r.request().url()).origin===app.url)return r.continue();report.external.push('blocked');return r.abort()});
 const page=await ctx.newPage();
 page.setDefaultTimeout(5500);
 page.on('pageerror',e=>report.errors.push(e.message.slice(0,140)));
 const query=async(path,body,code=200)=>{
   const a=body?await ctx.request.post(app.url+'/api/'+path,{data:body,headers:{origin:app.url}}):await ctx.request.get(app.url+'/api/'+path);
   if(code!==null)assert.equal(a.status(),code,path+' '+(code!==200?'rejection':'ok'));
   return a;
 };
 await query('session',{code:app.owner});
 return {app,query,page};
}
async function shot(locator,id){
 const file=name+'-'+id+'.jpg',data=await locator.screenshot({path:join(dir,file),type:'jpeg',quality:88,animations:'disabled'});
 report.shots.push({file,sha:hash(data)});
}
try{
 browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH,args:['--disable-background-networking','--disable-gpu','--disable-dev-shm-usage']});
 const a=await server('ambar'),b=await server('biru'),dest=await server('ambar');
 for(const [slug,contract] of Object.entries(scope)){
   const prefix=slug+'/',archive=async s=>await (await s.query(prefix+'archive')).body();
   const orig=await archive(a),incoming=JSON.parse(orig),old=await archive(b),empty=await archive(dest);
   const altered=structuredClone(incoming);
   altered.tables.siteSettings[0].siteName='Pustaka keluaran sintetis';
   const body={snapshot:altered,revision:1,confirm:'REPLACE'};
   const check=await b.query(prefix+'check',body,null),write=await b.query(prefix+'import',body,null);
   const unchanged=old.equals(await archive(b));
   const row={slug,marked:incoming.compositionTenant==='ambar',foreignCheck:check.status(),foreignImport:write.status(),unchanged,sha:hash(orig),tables:Object.keys(incoming.tables).length};
   report.profiles.push(row);
   assert.equal(incoming.sourceCommit,contract.commit);
   if(baseline){
     assert.equal(check.status(),200);assert.equal(write.status(),200);assert(!unchanged);
     await b.query(prefix+'rollback',{revision:2,confirm:'ROLLBACK'});
     assert(old.equals(await archive(b)));
   } else {
     assert(row.marked&&unchanged);assert.equal(check.status(),422);assert.equal(write.status(),422);
     const preview=await (await dest.query(prefix+'check',body)).json();
     assert.equal(preview.review.tenant,'ambar');assert.equal(preview.review.changed,1);
     assert.equal(preview.review.tables.length,row.tables);
     assert.equal(preview.review.tables.find(x=>x.name==='siteSettings').effect,'changed');
     const v1=await (await a.query(prefix+'backup')).json();
     assert(!('compositionTenant' in v1));
     const preview1=await (await dest.query(prefix+'check',{snapshot:v1,revision:1})).json();
     row.preserved=preview1.review.tables.filter(x=>x.effect==='preserved').length;
     assert.equal(row.preserved,contract.uncovered.length);
     const unmarked=structuredClone(altered);delete unmarked.compositionTenant;
     const oldCheck=await(await dest.query(prefix+'check',{...body,snapshot:unmarked})).json();
     assert(oldCheck.review.unmarkedV2);
     await dest.query(prefix+'import',{...body,snapshot:unmarked},422);
     assert(empty.equals(await archive(dest)));
     await dest.query(prefix+'import',{...body,snapshot:unmarked,sourceReviewed:true});
     assert.deepEqual(JSON.parse(await archive(dest)),altered);
     await dest.query(prefix+'rollback',{revision:2,confirm:'ROLLBACK'});
     assert(empty.equals(await archive(dest)));
     await dest.query(prefix+'import',{...body,revision:3});
     assert.deepEqual(JSON.parse(await archive(dest)),altered);
     await dest.query(prefix+'import',{...body,snapshot:incoming,revision:4});
     const restored=await archive(dest);row.restored=hash(restored);assert(orig.equals(restored));
     await dest.query(prefix+'rollback',{revision:5,confirm:'ROLLBACK'});
     assert.deepEqual(JSON.parse(await archive(dest)),altered);
     row.rollback=true;row.ownerReview=true;
   }
   const p=a.page,pb=slug==='personal-brand-os';
   await p.goto(a.app.url+(pb?'/admin':'/os/'+slug),{waitUntil:'networkidle'});
   if(!pb){await expect(p.locator('.switcher summary')).toHaveText('Pemilik');await p.locator('.switcher summary').tap()}
   const panel=p.locator(pb?'.backup':'.switcher .tray'),file=pb?panel.locator('input[type=file]'):panel.getByLabel('Periksa cadangan');
   const load=async v=>file.setInputFiles({name:'arsip-sintetis.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(v))});
   await load(altered);
   const confirm=p.getByLabel('Ketik REPLACE untuk mengganti');await expect(confirm).toBeVisible();
   if(!baseline){
     const review=panel.locator('[data-review]');await expect(review).toContainText('ambar');
     await review.locator('summary').tap();await expect(review.locator('tbody tr')).toHaveCount(row.tables);
     if(pb || slug==='agency-studio-os'){
       await p.evaluate(()=>document.documentElement.style.fontSize='200%');
       const r=await review.evaluate(e=>[e.scrollWidth,e.clientWidth,document.documentElement.scrollWidth,innerWidth]);
       assert(r[0]<=r[1]+1&&r[2]<=r[3],slug+JSON.stringify(r));
       await p.evaluate(()=>document.documentElement.style.fontSize='');
       const axe=await new AxeBuilder({page:p}).include('[data-review]').withTags(['wcag2a','wcag2aa','wcag21a','wcag21aa']).analyze();
       report.audits.push({slug,passed:axe.passes.length,violations:axe.violations.map(v=>v.id),font200:r});
       assert.deepEqual(axe.violations.map(v=>v.id),[]);
       if(pb)await shot(review,'tables');
     }
     await review.locator('summary').tap();
     for(const width of [320,390]){
       await p.setViewportSize({width,height:844});
       const result=await panel.evaluate(el=>[document.documentElement.scrollWidth,el.scrollWidth,el.clientWidth]);
       assert(result[0]<=width&&result[1]<=result[2]+1,slug+JSON.stringify(result));
     }
   }
   if(['personal-brand-os','agency-studio-os'].includes(slug)){
     await panel.getByRole('status').last().evaluate(el=>el.scrollIntoView({block:'center'}));
     await shot(panel,slug);
   }
   if(!baseline){
     const unmarked=structuredClone(altered);delete unmarked.compositionTenant;
     await load(unmarked);
     const box=panel.getByRole('checkbox',{name:/memeriksa asal/});
     await expect(box).toBeVisible();await confirm.fill('REPLACE');
     const btn=panel.getByRole('button',{name:'Ganti isi lokal'});await expect(btn).toBeDisabled();
     await box.check();await expect(btn).toBeEnabled();
     await load(unmarked);await expect(box).not.toBeChecked();await expect(confirm).toHaveValue('');
     await load(await (await a.query(prefix+'backup')).json());
     await expect(panel.getByText(/Cadangan v1 tidak memuat/)).toBeVisible();
     await confirm.fill('REPLACE');await expect(btn).toBeDisabled();
     await box.check();await expect(btn).toBeEnabled();
     await load(altered);await expect(box).toHaveCount(0);await expect(confirm).toHaveValue('');
     assert(orig.equals(await archive(a)));
   }
   console.log('PASS',slug,check.status(),write.status(),unchanged);
 }
 assert.equal(report.profiles.length,8);assert.deepEqual(report.external,[]);assert.deepEqual(report.errors,[]);
}finally{
 await writeFile(join(dir,'tenant-'+name+'.json'),JSON.stringify(report,null,2));
 await browser?.close();await Promise.all(instances.map(x=>x.stop()));
}
