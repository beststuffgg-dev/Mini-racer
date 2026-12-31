// The start picture and the one-colour Android icon. Usage: node splash.js DIR (after python3 logo.py DIR)
const {chromium}=require('playwright');const fs=require('fs');const G=process.argv[2]+'/';
const svg=n=>fs.readFileSync(G+n+'.svg','utf8'),link=s=>'data:image/svg+xml,'+encodeURIComponent(s),u=n=>link(svg(n));
(async()=>{const b=await chromium.launch();
const p=await b.newPage({viewport:{width:900,height:420}});
await p.setContent(`<body style="margin:0;background:#17120e;text-align:center"><img width=230 src="${u('emblem')}"><br><img width=460 src="${u('logo')}">`);
await p.screenshot({path:G+'splash.png'});
// The silhouette, as small as Android wants it.
await p.setViewportSize({width:432,height:432});
await p.setContent(`<body style="margin:0;background:transparent"><img style="display:block" src="${link(svg('silhouette').replace('scale(1.0)','scale(0.68)'))}">`);
await p.screenshot({path:G+'icon_monochrome.png',omitBackground:true});await b.close()})()
