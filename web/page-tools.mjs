// Keep all raw non-tracking fields, including their spelling, order and encoding.
const tracking = /^(?:utm_[a-z0-9_]+|fbclid|gclid|dclid|msclkid|igshid|mc_cid|mc_eid|_hsenc|_hsmi|twclid|ttclid)$/i;
const signed = /^(?:x-amz-.*|x-goog-.*|signature|sig|token|access_token|expires|policy|key-pair-id)$/i;
export function scanLink(value){
  if(typeof value!=='string'||value.length>8192||/[\u0000-\u0020\u007f-\u009f\u202a-\u202e\u2066-\u2069\\]/u.test(value)||!/^https?:\/\//i.test(value))return null;
  try{
    const u=new URL(value);
    const h=u.hostname.toLowerCase().replace(/\.+$/,'');
    if(!h||u.username||u.password||['tauri.localhost','ipc.localhost','asset.localhost'].includes(h))return null;
    return {url:u.href,host:u.host};
  }catch{return null;}
}
export function cleanPageLink(value){
  const link=scanLink(value);
  if(!link)return null;
  const match=/^([^?#]*)(?:\?([^#]*))?(#.*)?$/.exec(value);
  if(!match||!match[2])return value;
  const pairs=match[2].split('&').map(raw=>{
    try{return {raw,key:decodeURIComponent(raw.split('=',1)[0].replace(/\+/g,' '))};}
    catch{return {raw,key:''};}
  });
  if(pairs.some(({key})=>signed.test(key)))return value;
  const kept=pairs.filter(({key})=>!tracking.test(key));
  if(kept.length===pairs.length)return value;
  return match[1]+(kept.length?'?'+kept.map(({raw})=>raw).join('&'):'')+(match[3]??'');
}
export function cropRegion(a,b,width,height){
  const coord=(n,max)=>Math.max(0,Math.min(max,n));
  const x=Math.floor(coord(Math.min(a.x,b.x),width)), y=Math.floor(coord(Math.min(a.y,b.y),height));
  return {x,y,width:Math.ceil(coord(Math.max(a.x,b.x),width))-x,height:Math.ceil(coord(Math.max(a.y,b.y),height))-y};
}
