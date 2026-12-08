// Independent bounded reference model; no compiler or Rust implementation is executed.
// For inclusive integer intervals, endpoint containment is equivalent to set inclusion. Substitutability requires old inputs subset new inputs and new outputs subset old outputs. This checks declared intervals, not implementation behavior.
// Run: node formal/interval-oracle.mjs
// Scope: all nonempty intervals over [-3,3], with deliberately defective controls.
function contractsAudit(){
 const intervals=[];for(let a=-3;a<=3;a++)for(let b=a;b<=3;b++)intervals.push([a,b]);
 const contains=(a,b)=>a[0]<=b[0]&&b[1]<=a[1];
 const subset=(a,b)=>{for(let x=a[0];x<=a[1];x++)if(x<b[0]||x>b[1])return false;return true};
 let checked=0,reversedInput=0,reversedOutput=0;
 for(const oi of intervals)for(const ni of intervals)for(const oo of intervals)for(const no of intervals){
 const oracle=subset(oi,ni)&&subset(no,oo);
 if((contains(ni,oi)&&contains(oo,no))!==oracle)throw Error("contract mismatch");
 if((contains(oi,ni)&&contains(oo,no))!==oracle)reversedInput++;
 if((contains(ni,oi)&&contains(no,oo))!==oracle)reversedOutput++;
 checked++;
 }
 if(!reversedInput||!reversedOutput)throw Error("negative controls survived");
 return {checked,reversedInput,reversedOutput}
}
console.log(JSON.stringify(contractsAudit()));
