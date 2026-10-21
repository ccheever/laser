const state = Array(64).fill(0);
function clearState() { state.fill(0); }
function replaceState(values) { for(let i=0;i<64;i++) state[i]=values[i]; }
function checked(x) { if (!Number.isInteger(x) || x < -2147483648 || x > 2147483647) throw Error('overflow'); return x; }
function add(a,b) { return checked(a+b); }
function mul(a,b) { return checked(a*b); }
function read(i) { if (i<0 || i>=64) throw Error('bounds'); return state[i]; }
function run(kind,seed,n) {
  let x=seed&65535, acc=0;
  for(let i=0;i<n;i++) {
    x=(mul(x,33)^i)&65535;
    x=add(x, (x&1)?17:3)&65535;
    let v=x;
    if(kind==='reducer') { let idx=i&63; v=add(add(read(idx),x),2)&65535; state[idx]=v; v=host(v,1); }
    else if(kind==='heavy') v=host(x,1);
    acc=add(acc,v)&1073741823;
  }
  return kind==='batch'?host(acc,n):acc;
}
