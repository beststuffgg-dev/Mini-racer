// The start picture and the one-colour Android icon. Usage: node splash.js DIR (after python3 logo.py DIR)
const {chromium}=require('playwright');const fs=require('fs');const G=process.argv[2]+'/';
const u=n=>'data:image/svg+xml,'+encodeURIComponent(fs.readFileSync(G+n+'.svg','utf8'));
(async()=>{const b=await chromium.launch();
const p=await b.newPage({viewport:{width:900,height:420}});
await p.setContent(`<body style="margin:0;background:#17120e;text-align:center"><img width=250 src="${u('emblem')}"><br><img width=760 src="${u('logo')}">`);
await p.screenshot({path:G+'splash.png'});
// Brightness becomes opacity, all white.
const out=await p.evaluate(async u=>{const i=new Image();i.src=u;await i.decode();const c=document.createElement('canvas');c.width=c.height=432;const x=c.getContext('2d');x.drawImage(i,0,0,432,432);const d=x.getImageData(0,0,432,432);for(let k=0;k<d.data.length;k+=4){const l=Math.max(0,(d.data[k]-23)/(242-23));d.data[k+3]=Math.min(255,d.data[k+3]*l);d.data[k]=d.data[k+1]=d.data[k+2]=255}x.putImageData(d,0,0);return c.toDataURL().split(',')[1]},u('icon_foreground_circle'));
fs.writeFileSync(G+'icon_monochrome.png',Buffer.from(out,'base64'));await b.close()})()
