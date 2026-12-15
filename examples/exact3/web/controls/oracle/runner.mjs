// Execute the published handler and reconciliation code as emitted. Model
// the few tree operations used here. No browser, transport or app policy.
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
import assert from 'node:assert/strict';
const read=name=>readFileSync(process.argv[2]+'/'+name,'utf8');
class Element {
    constructor(tag) {
        this.localName=tag;
        this.dataset={};
        this.children=[];
        this.style={setProperty(){},removeProperty(){}};
        this.attrs=new Map();
        this.text='';
        this.index=0;
        this.nodeType=1;
        this.isConnected=true;
        this.disabled=this.checked=false;
    }
    setAttribute(k,v) {
        this.attrs.set(k,String(v));
        if(k.startsWith('data-')) this.dataset[k.slice(5)]=v;
        if(['disabled','checked','selected'].includes(k)) this[k]=true;
        if(['value','type','min','max','step'].includes(k)) this[k]=String(v);
    }
    getAttribute(k){return this.attrs.get(k)??null}
    hasAttribute(k){return this.attrs.has(k)}
    removeAttribute(k){this.attrs.delete(k);if(k==='disabled')this.disabled=false}
    get options(){return this.children}
    get selectedIndex(){return this.children.findIndex(o=>o.selected)}
    set selectedIndex(i){this.children.forEach((o,j)=>{o.selected=j===i})}
    get value(){return this.localName==='select'?this.options[this.selectedIndex]?.value??'':this.val??''}
    set value(v){if(this.localName==='select')this.selectedIndex=this.options.findIndex(o=>o.value===v);else this.val=String(v)}
    get firstElementChild(){return this.children[0]??null}
    get firstChild(){return this.firstElementChild??(this.text?{nodeType:3,data:this.text}:null)}
    get nextElementSibling(){const a=this.parentElement.children;return a[a.indexOf(this)+1]??null}
    get textContent(){return this.text+this.children.map(n=>n.textContent).join('')}
    set textContent(s){this.text=s;this.children=[]}
    insertBefore(n,c){n.remove();n.parentElement=this;this.children.splice(c?this.children.indexOf(c):this.children.length,0,n)}
    remove(){if(this.parentElement){const a=this.parentElement.children;a.splice(a.indexOf(this),1);this.parentElement=null}}
    contains(n){return n===this||this.children.some(c=>c.contains(n))}
    matches(s){return this.disabled&&s.includes(':disabled')}
    closest(){return null}
    querySelectorAll(s){return this.children.flatMap(c=>[...(s.split(',').includes(c.localName)?[c]:[]),...c.querySelectorAll(s)])}
    addEventListener(name,f){this['on'+name]=f}
}

function launch(name) {
    const html=read(name+'.html');
    const root=new Element('body');
    const [markup,tail]=html.split('<body>')[1].split('<script>');
    const script=tail.split('</script>')[0];
    let node=root;
    for(const match of markup.matchAll(/<(\/?)(\w+)([^>]*)>|([^<]+)/g)){
        if(match[4]){node.text+=match[4];continue}
        if(match[1]){node=node.parentElement;continue}
        const child=new Element(match[2]);
        for(const [,key,value] of match[3].matchAll(/([\w-]+)(?:="([^"]*)")?/g))child.setAttribute(key,value??'');
        node.insertBefore(child,null);
        if(child.localName!=='input')node=child;
    }
    assert.equal(node,root);
    const document={currentScript:{parentElement:root,remove(){}},activeElement:null,createElement:tag=>new Element(tag)};
    const context={crypto,structuredClone,document,URL,performance,addEventListener(){},removeEventListener(){},console,queueMicrotask,AbortController};
    context.window=context;
    runInNewContext(script,context,{timeout:2000,filename:name});
    return root;
}
let pages=0,states=0;
for(const mode of ['release','development']){
    const variants=[['select','select',[null,'a','c']],['range-input-false','range',[null,'3','8','12','-1','2.25']]];
    for(const kind of ['checkbox','switch']) for(const accept of [false,true])
        variants.push([kind+'-input-'+accept+'-false',kind,[null,true,false],accept]);
    for(const [page,kind,inputs,accept] of variants){
        const expected=JSON.parse(read(kind+'-runner'+(accept===undefined?'':'-'+accept)+'.json'));
        const root=launch(page+'-'+mode);
        pages++;
        const data=inputs.map(event=>{
            const [n]=root.querySelectorAll('input,select');
            if(event!==null){
                if(typeof event==='boolean') n.checked=event;
                else n.value=event;
                const send=type=>n['on'+type]({target:n,currentTarget:n,type,stopPropagation(){},preventDefault(){}});
                send('input');
                if(kind==='select')send('change');
            }
            const [updated]=root.querySelectorAll('input,select');
            const role=updated.getAttribute('role'),name=updated.getAttribute('aria-label');
            states++;
            if(kind==='select')return {role,name,disabled:updated.disabled,model:updated.value,value:updated.options[updated.selectedIndex].textContent};
            if(kind==='range')return {role,name,min:Number(updated.min),max:Number(updated.max),value:Number(updated.value)};
            return {role,name,checked:String(updated.checked)};
        });
        assert.deepEqual(data,expected,page+' '+mode);
    }
}
console.log(JSON.stringify({pages,states}));
