/* @ref LLP 0007#build-9-author-frictions--2026-10-24 — P68/P72: explicit owned capability state */
static lsr_entry *lsr_entry_find(lsr_entry *e, lsr_buf *key) {
    for (; e; e=e->next) if (!e->unlinked && eq_buf(&e->key, key)) return e;
    return NULL;
}
static lsr_entry *lsr_entry_set(lsr_entry **head, lsr_buf *key, lsr_buf *value, bool directory) {
    lsr_entry *e=lsr_entry_find(*head, key);
    if (e && e->directory && !directory) { lsr_entry_retire(head,e); e=NULL; }
    if (!e) { e=lsr_alloc(sizeof(*e)); *e=(lsr_entry){.key=copy_buf(key), .next=*head}; *head=e; }
    drop_buf(&e->value); e->value=copy_buf(value); e->directory=directory; return e;
}
static lsr_caps *lsr_caps_new(bool host, int count, char **values) {
    lsr_caps *c=lsr_alloc(sizeof(*c));
    *c=(lsr_caps){.rc=1, .host=host, .cwd=host ? getcwd(NULL, 0) : strdup("/"), .count=count, .values=values};
    c->output_tail=&c->output;
    if (!host) { lsr_buf root=lsr_buf_lit("/",1), empty={0}; lsr_entry_set(&c->files,&root,&empty,true); drop_buf(&root); }
    return c;
}
static void lsr_require_fake(lsr_caps *c) { if (c->host) lsr_trap("E_FORGED_CAPABILITY", "operation requires fake capability"); }
static void lsr_caps_print(lsr_caps *c, lsr_buf *text) {
    if (c->host) { fwrite(buf_data(text),1,(size_t)text->len,stdout); return; }
    lsr_entry *e=lsr_alloc(sizeof(*e)); *e=(lsr_entry){.value=copy_buf(text)}; *c->output_tail=e; c->output_tail=&e->next;
}
static bool lsr_caps_env_get(lsr_caps *c, lsr_buf *key, lsr_buf *out) {
    if (c->host) return lsr_env_get(key,out);
    lsr_entry *e=lsr_entry_find(c->env,key); if (!e) return false; *out=copy_buf(&e->value); return true;
}
static void lsr_caps_env_set(lsr_caps *c, lsr_buf *key, lsr_buf *value) { lsr_require_fake(c); lsr_entry_set(&c->env,key,value,false); }
/* Fake paths use the same lexical component stack as Pilot, rooted at '/'. */
static char *lsr_fake_path(const char *base, lsr_buf *name, bool absolute) {
    if (memchr(buf_data(name),0,(size_t)name->len) || memchr(buf_data(name),'\\',(size_t)name->len)) return NULL;
    char *text=lsr_cstr(name), *p=text;
    if (absolute) while (*p=='/') p++;
    else if (*p=='/') { free(text); return NULL; }
    size_t base_len=strlen(base), n=base_len;
    char *out=lsr_alloc(base_len+(size_t)name->len+2); memcpy(out,base,n+1);
    size_t *stack=lsr_alloc(((size_t)name->len+1)*sizeof(size_t)), depth=0;
    char *part;
    while (p) {
        part=p; char *end=strchr(p,'/'); if (end) { *end=0; p=end+1; } else p=NULL;
        if (!*part || !strcmp(part,".")) continue;
        if (!strcmp(part,"..")) { if (!depth) { free(out); out=NULL; break; } n=stack[--depth]; out[n]=0; }
        else { stack[depth++]=n; if (n && out[n-1]!='/') out[n++]='/'; size_t len=strlen(part); memcpy(out+n,part,len+1); n+=len; }
    }
    free(stack); free(text); return out;
}
static lsr_entry *lsr_file(lsr_caps *c, const char *path) {
    lsr_buf key={.ptr=(uint8_t*)path,.len=strlen(path)}; return lsr_entry_find(c->files,&key);
}
static int lsr_fake_parent(lsr_caps *c, char *path) {
    if (!strcmp(path,"/")) return -1;
    char *slash=strrchr(path,'/');
    lsr_entry *parent;
    if (slash==path) parent=lsr_file(c,"/");
    else { *slash=0; parent=lsr_file(c,path); *slash='/'; }
    return !parent ? 0 : !parent->directory ? 4 : -1;
}
static void lsr_seed(lsr_caps *c, lsr_buf *name, lsr_buf *data) {
    lsr_require_fake(c); char *path=lsr_fake_path("/",name,true);
    if (!path) lsr_trap("E_TYPE_MISMATCH", "anchored seed path");
    lsr_buf empty={0};
    for (char *p=path+1; *p; p++) if (*p=='/') { *p=0; if (!lsr_file(c,path)) { lsr_buf key={.ptr=(uint8_t*)path,.len=strlen(path)}; lsr_entry_set(&c->files,&key,&empty,true); } *p='/'; }
    lsr_buf key={.ptr=(uint8_t*)path,.len=strlen(path)}; lsr_entry_set(&c->files,&key,data,false); free(path);
}
static lsr_host_result lsr_caps_dir(lsr_caps *c, lsr_buf *name, bool write) {
    if (c->host) {
        if (write) lsr_trap("E_UNSUPPORTED", "native host write_dir");
        if (name->len && buf_data(name)[0]=='/') return lsr_read_dir(name);
        if (!c->cwd) { lsr_host_result r=lsr_host_error(5); r.message=lsr_buf_lit("working directory unavailable",29); return r; }
        lsr_buf path=lsr_buf_lit(c->cwd,strlen(c->cwd)); append_buf(&path,(uint8_t*)"/",1); append_buf(&path,buf_data(name),name->len);
        lsr_host_result r=lsr_read_dir(&path); drop_buf(&path); return r;
    }
    char *path=lsr_fake_path("/",name,true); if (!path) return lsr_host_error(3);
    lsr_entry *e=lsr_file(c,path);
    if (!e || !e->directory) { free(path); return lsr_host_error(e ? 4 : 0); }
    lsr_host_result r=lsr_host_error(-1); r.dir=lsr_alloc(sizeof(lsr_dir));
    e->handles++;
    *r.dir=(lsr_dir){.rc=1,.fd=-1,.path=path,.fake=clone_lsr_caps(&c),.node=e,.write=write}; return r;
}
static lsr_host_result lsr_fake_op(lsr_dir *d, lsr_buf *name, lsr_buf *data, unsigned op) {
    if (!d->fake) { if (op==0) return lsr_dir_read(&d,name); lsr_trap("E_UNSUPPORTED","native host directory mutation"); }
    if (op>=1 && op<=3 && !d->write) return lsr_host_error(1);
    char *path=lsr_fake_path(d->path,name,false); if (!path) return lsr_host_error(3);
    lsr_caps *c=d->fake; lsr_host_result r=lsr_host_error(-1);
    lsr_entry *e;
    if (d->node->unlinked) {
        if (strcmp(path,d->path)) { free(path); return lsr_host_error(0); }
        e=d->node;
    } else {
        int parent=lsr_fake_parent(c,path);
        if (parent>=0) { free(path); return lsr_host_error(parent); }
        e=lsr_file(c,path);
    }
    if (op==0) { if (!e || e->directory) r.error=e ? 4 : 0; else r.value=copy_buf(&e->value); }
    else if (op==4) {
        if (!e || !e->directory) r.error=e ? 4 : 0;
        else { e->handles++; r.dir=lsr_alloc(sizeof(lsr_dir)); *r.dir=(lsr_dir){.rc=1,.fd=-1,.path=strdup(path),.fake=clone_lsr_caps(&c),.node=e,.write=d->write}; }
    } else if (op==1 || op==2) {
        if (e && (op==2 || e->directory)) r.error=op==2 ? 2 : 4;
        else { lsr_buf key={.ptr=(uint8_t*)path,.len=strlen(path)}, empty={0}; lsr_entry_set(&c->files,&key,data ? data : &empty,false); }
    } else {
        if (!strcmp(path,d->path)) r.error=3;
        else if (!e) r.error=0;
        else {
            size_t n=strlen(path);
            if (e->directory) for (lsr_entry *p=c->files;p;p=p->next) if (!p->unlinked && p->key.len>n && !memcmp(buf_data(&p->key),path,n) && buf_data(&p->key)[n]=='/') r.error=1;
            if (r.error<0) {
                if (e->directory) lsr_entry_retire(&c->files,e);
                else { lsr_entry **p=&c->files; while (*p!=e) p=&(*p)->next; *p=e->next; e->next=NULL; lsr_entries_drop(e); }
            }
        }
    }
    free(path); return r;
}
static lsr_dir *lsr_read_only(lsr_dir *d) {
    if (!d->fake) return clone_lsr_dir(&d);
    lsr_dir *out=lsr_alloc(sizeof(*out)); *out=*d; out->rc=1; out->path=strdup(d->path); out->write=false;
    out->node->handles++; out->fake=clone_lsr_caps(&d->fake); return out;
}

static lsr_host_result lsr_fake_list(lsr_dir *d) {
    if (!d->fake) lsr_trap("E_UNSUPPORTED", "native host directory listing");
    lsr_host_result r=lsr_host_error(-1);
    if (d->node->unlinked) return r;
    int parent=lsr_fake_parent(d->fake,d->path);
    if (parent>=0) return lsr_host_error(parent);
    size_t n=strlen(d->path); if (n==1) n=0;
    for (lsr_entry *p=d->fake->files; p; p=p->next) {
        const uint8_t *key=buf_data(&p->key);
        if (p->unlinked || p->key.len<=n+1 || memcmp(key,d->path,n) || key[n]!='/') continue;
        uint64_t end=n+1; while (end<p->key.len && key[end]!='/') end++;
        lsr_buf name={.ptr=(uint8_t*)key+n+1,.len=end-n-1};
        lsr_entry **at=&r.entries;
        while (*at && cmp_buf(&(*at)->value,&name)<0) at=&(*at)->next;
        if (*at && eq_buf(&(*at)->value,&name)) continue;
        lsr_entry *e=lsr_alloc(sizeof(*e)); *e=(lsr_entry){.value=copy_buf(&name),.next=*at}; *at=e;
    } return r;
}
