// Verification only: decode browser PNGs and compare every channel without masks/tolerance.
const fs = require('node:fs'), path = require('node:path'), zlib = require('node:zlib');
function png(file) {
 const bytes = fs.readFileSync(file), data = [];
 let width, height, channels;
 for (let at = 8; at < bytes.length;) {
  const n = bytes.readUInt32BE(at), type = bytes.toString('ascii', at + 4, at + 8), chunk = bytes.subarray(at + 8, at + 8 + n);
  if (type === 'IHDR') {
   width = chunk.readUInt32BE(0); height = chunk.readUInt32BE(4);
   if (chunk[8] !== 8 || chunk[12] !== 0 || ![2,6].includes(chunk[9])) throw Error('unsupported browser PNG format');
   channels = chunk[9] === 6 ? 4 : 3;
  } else if (type === 'IDAT') data.push(chunk);
  at += n + 12;
 }
 const raw = zlib.inflateSync(Buffer.concat(data)), stride = width * channels, pixels = Buffer.alloc(width * height * 4);
 let previous = Buffer.alloc(stride), at = 0;
 const paeth = (a,b,c) => { const p=a+b-c, x=Math.abs(p-a), y=Math.abs(p-b), z=Math.abs(p-c); return x<=y&&x<=z?a:y<=z?b:c; };
 for (let y = 0; y < height; y++) {
  const filter = raw[at++], row = Buffer.alloc(stride);
  for (let x = 0; x < stride; x++) {
   const left = x >= channels ? row[x-channels] : 0, up = previous[x], corner = x >= channels ? previous[x-channels] : 0;
   const predict = [0,left,up,Math.floor((left+up)/2),paeth(left,up,corner)][filter];
   if (predict === undefined) throw Error('unsupported PNG filter');
   row[x] = (raw[at++] + predict) & 255;
  }
  for (let x=0;x<width;x++) for(let c=0;c<4;c++) pixels[(y*width+x)*4+c] = c<channels?row[x*channels+c]:255;
  previous = row;
 }
 return {width,height,pixels};
}
function compare(original, rust, region) {
 const a=png(original),b=png(rust);
 if(a.width!==b.width||a.height!==b.height) return {passed:false,dimensions:[[a.width,a.height],[b.width,b.height]]};
 const [left,top,width,height]=region||[0,0,a.width,a.height];
 let changed=0,maximum=0,total=0,minX=a.width,minY=a.height,maxX=-1,maxY=-1;
 for(let y=top;y<top+height;y++)for(let x=left;x<left+width;x++){
  let different=false;
  for(let c=0;c<4;c++){const d=Math.abs(a.pixels[(y*a.width+x)*4+c]-b.pixels[(y*b.width+x)*4+c]);maximum=Math.max(maximum,d);total+=d;if(d)different=true;}
  if(different){changed++;minX=Math.min(minX,x);maxX=Math.max(maxX,x);minY=Math.min(minY,y);maxY=Math.max(maxY,y);}
 }
 return {passed:changed===0,pixels:width*height,changed,maximumChannelDifference:maximum,totalChannelDifference:total,bounds:changed?[minX,minY,maxX,maxY]:null};
}
if(require.main===module){
 const dir=path.join(__dirname,'screenshots'),result={};
 for(const name of ['graph-layout-seed','graph-pointer-state']){
  const a=path.join(dir,'original-'+name+'.png'),b=path.join(dir,'rust-'+name+'.png');
  result[name]={full:compare(a,b),graph:compare(a,b,[0,75,1020,725]),sidebar:compare(a,b,[1020,75,260,725])};
 }
 fs.writeFileSync(path.join(__dirname,'pixel-diff-final.json'),JSON.stringify(result,null,2)+'\n');
 console.log(JSON.stringify(result));
 if(Object.values(result).some(x=>!x.full.passed))process.exitCode=1;
}
module.exports={png,compare};
