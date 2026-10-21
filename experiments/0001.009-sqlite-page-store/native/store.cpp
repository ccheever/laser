#include "page_store.h"
#include <cerrno>
#include <cstdio>
#include <climits>
#include <csignal>
#include <cstdlib>
#include <cstring>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

namespace {
constexpr unsigned PAGE = 512, MAX_PAGES = 32, SLOTS = 3, RECORDS = 30;
constexpr uint64_t FNV_OFFSET = UINT64_C(14695981039346656037);
uint16_t get16(const unsigned char *p) { return uint16_t(p[0]) | uint16_t(p[1]) << 8; }
uint32_t get32(const unsigned char *p) { uint32_t x = 0; for (int i=3;i>=0;--i) x=x*256+p[i]; return x; }
uint64_t get64(const unsigned char *p) { uint64_t x = 0; for (int i=7;i>=0;--i) x=x*256+p[i]; return x; }
void put16(unsigned char *p, uint16_t x) { for (unsigned i=0;i<2;++i) { p[i]=x&255; x>>=8; } }
void put32(unsigned char *p, uint32_t x) { for (unsigned i=0;i<4;++i) { p[i]=x&255; x>>=8; } }
void put64(unsigned char *p, uint64_t x) { for (unsigned i=0;i<8;++i) { p[i]=x&255; x>>=8; } }
uint64_t hash(const unsigned char *p, size_t n) { uint64_t h=FNV_OFFSET; for(size_t i=0;i<n;++i) h=(h^p[i])*UINT64_C(1099511628211); return h; }
void seal(unsigned char *p) { put64(p+504,hash(p,504)); }
bool bug(ps_env *e,const char *name) { return e->bug && std::strcmp(e->bug,name)==0; }
bool fail(ps_env *e,const char *kind,const char *site) {
  if (!e->fault_kind || std::strcmp(e->fault_kind,kind)!=0) return false;
  ++e->fault_count;
  if(!e->fault_triggered) e->fault_site=site;
  if (!e->fault_at || e->fault_count<e->fault_at || (!e->persistent && e->fault_count!=e->fault_at)) return false;
  ++e->fault_triggered; e->fault_site=site; return true;
}
void event(ps_env *e,const char *op,const char *file,const char *site,bool ok,
           uint64_t offset=0,uint64_t length=0,const unsigned char *data=nullptr,bool applied=false) {
  ++e->trace_seq;
  if(e->trace) {
    std::fprintf(e->trace,"{\"seq\":%llu,\"op\":\"%s\",\"file\":\"%s\",\"site\":\"%s\",\"ok\":%s,\"offset\":%llu,\"length\":%llu,\"applied\":%s,\"data\":\"",
      (unsigned long long)e->trace_seq,op,file,site,ok?"true":"false",(unsigned long long)offset,(unsigned long long)length,applied?"true":"false");
    if(data) for(uint64_t i=0;i<length;++i) std::fprintf(e->trace,"%02x",data[i]);
    std::fprintf(e->trace,"\",\"error\":\"%s\",\"effect\":%llu}\n",ok?"OK":"IO",(unsigned long long)(applied?length:0));
    std::fflush(e->trace);
  }
  if(e->stop_after && e->trace_seq==e->stop_after) ::raise(SIGSTOP);
  if(e->crash_at && e->trace_seq==e->crash_at) ::_exit(86);
}
void *allocate(ps_env *e,size_t n,const char *site) {
  if(fail(e,"alloc",site)) return nullptr;
  void *p=std::malloc(n); if(!p) return nullptr;
  ++e->allocations; ++e->live_allocations; e->allocation_bytes+=n; e->live_bytes+=n;
  if(e->live_bytes>e->peak_bytes) e->peak_bytes=e->live_bytes;
  return p;
}
void release(ps_env *e,void *p,size_t n) { if(p) { std::free(p); --e->live_allocations; e->live_bytes-=n; } }
int open_file(ps_env *e,const char *path,int flags,const char *file,const char *site) {
  bool injected=fail(e,"io",site); int fd=injected ? -1 : ::open(path,flags,0600);
  if(fd>=0) ++e->owned_fds;
  event(e,"open",file,site,fd>=0,0,uint64_t(flags),nullptr,fd>=0); return fd;
}
ps_error close_file(ps_env *e,int &fd,const char *file) {
  if(fd<0) return PS_OK;
  if(fail(e,"io","close")) { event(e,"close",file,"close",false); return PS_IO; }
  // Linux consumes the descriptor even when close reports a delayed I/O error.
  int r=::close(fd); fd=-1; --e->owned_fds;
  event(e,"close",file,"close",r==0,0,0,nullptr,true);
  return r==0?PS_OK:PS_IO;
}
ps_error file_size(ps_env *e,int fd,const char *file,uint64_t &n) {
  struct stat st; bool injected=fail(e,"io","fstat"); int r=injected ? -1 : ::fstat(fd,&st);
  event(e,"stat",file,"fstat",r==0); if(r || st.st_size<0) return PS_IO;
  n=uint64_t(st.st_size); return PS_OK;
}
ps_error read_file(ps_env *e,int fd,const char *file,void *out,size_t n,uint64_t off,const char *site) {
  ++e->reads;
  if(fail(e,"io",site)) { event(e,"read",file,site,false,off,n); return PS_IO; }
  ssize_t r=::pread(fd,out,n,off); if(r>0) e->read_bytes+=uint64_t(r);
  event(e,"read",file,site,r==ssize_t(n),off,r<0?0:uint64_t(r));
  return r==ssize_t(n)?PS_OK:PS_IO;
}
ps_error write_file(ps_env *e,int fd,const char *file,const void *in,size_t n,uint64_t off,const char *site) {
  ++e->writes; bool injected=fail(e,"io",site); size_t wanted=injected?n/2:n;
  ssize_t r=::pwrite(fd,in,wanted,off); if(r>0) e->write_bytes+=uint64_t(r);
  event(e,"write",file,site,!injected && r==ssize_t(n),off,r<0?0:uint64_t(r),static_cast<const unsigned char *>(in),r>0);
  return !injected && r==ssize_t(n)?PS_OK:PS_IO;
}
ps_error truncate_file(ps_env *e,int fd,const char *file,uint64_t n,const char *site) {
  ++e->truncates; bool injected=fail(e,"io",site); int r=injected ? -1 : ::ftruncate(fd,n);
  event(e,"truncate",file,site,r==0,0,n,nullptr,r==0); return r==0?PS_OK:PS_IO;
}
ps_error sync_file(ps_env *e,int fd,const char *file,const char *site) {
  ++e->syncs; bool injected=fail(e,"io",site); int r=::fsync(fd);
  event(e,"sync",file,site,!injected && r==0,0,0,nullptr,r==0); return !injected && r==0?PS_OK:PS_IO;
}
struct Slot { unsigned char bytes[PAGE]; uint64_t generation, age; unsigned page, pins, readers; bool writer,valid,dirty; };
struct Token { unsigned slot,page; uint64_t generation; bool write; };
struct Group { Token tokens[3]; unsigned count; };
struct Request { unsigned page; bool write, fresh; };
}
struct ps_store {
  ps_env *env; int db,journal,dir; ps_style style;
  unsigned pages,records,cursors; uint64_t epoch,serial,clock;
  bool transaction,poisoned,busy,journal_pending,snapshot_valid,initialized,uncertain;
  size_t snapshot_size; unsigned char *snapshot;
  Slot slots[SLOTS];
};
namespace {
ps_error page_valid(ps_store *s,const unsigned char *p,unsigned id) {
  ++s->env->validations;
  if(get64(p+504)!=hash(p,504)) return PS_FORMAT;
  unsigned type=get16(p), count=get16(p+2);
  if(count>RECORDS || type!=(id==1?2:1)) return PS_FORMAT;
  if(id==1 && !count) return PS_FORMAT;
  for(unsigned i=(id==1?4:8);i<16;++i) if(p[i]) return PS_FORMAT;
  for(unsigned i=16+16*count;i<504;++i) if(p[i]) return PS_FORMAT;
  if(id!=1 && get32(p+4) && (get32(p+4)<2 || get32(p+4)>=s->pages)) return PS_FORMAT;
  uint64_t previous=0;
  for(unsigned i=0;i<count;++i) {
    uint64_t key=get64(p+16+16*i);
    if(i && key<=previous) return PS_FORMAT;
    previous=key;
    if(id==1 && (get32(p+24+16*i)<2 || get32(p+24+16*i)>=s->pages || get32(p+28+16*i))) return PS_FORMAT;
  }
  return PS_OK;
}
ps_error flush(ps_store *s,Slot &slot) {
  if(!slot.valid || !slot.dirty) return PS_OK;
  seal(slot.bytes);
  ps_error r=write_file(s->env,s->db,"db",slot.bytes,PAGE,uint64_t(slot.page)*PAGE,"cache-write");
  if(r==PS_OK) slot.dirty=false; else s->poisoned=true;
  return r;
}
ps_error load(ps_store *s,const Request &request,unsigned &index) {
  ++s->env->page_lookups;
  for(unsigned i=0;i<SLOTS;++i) if(s->slots[i].valid && s->slots[i].page==request.page) {
    ++s->env->cache_hits; index=i; s->slots[i].age=++s->clock; return PS_OK;
  }
  unsigned candidate=SLOTS;
  for(unsigned i=0;i<SLOTS;++i) if(!s->slots[i].pins && (candidate==SLOTS || !s->slots[i].valid || s->slots[i].age<s->slots[candidate].age)) candidate=i;
  if(candidate==SLOTS) return PS_CAPACITY;
  Slot &slot=s->slots[candidate];
  ps_error r=flush(s,slot); if(r!=PS_OK) return r;
  if(slot.generation==UINT64_MAX) return PS_CAPACITY;
  if(slot.valid) ++s->env->evictions;
  slot.valid=false; ++slot.generation;
  if(request.fresh) std::memset(slot.bytes,0,PAGE);
  else {
    r=read_file(s->env,s->db,"db",slot.bytes,PAGE,uint64_t(request.page)*PAGE,"cache-read");
    if(r!=PS_OK) return r;
    r=page_valid(s,slot.bytes,request.page); if(r!=PS_OK) return r;
  }
  slot.page=request.page; slot.valid=true; slot.dirty=false; slot.age=++s->clock; index=candidate;
  return PS_OK;
}
void unreserve(ps_store *s,Group &group) {
  for(unsigned i=0;i<group.count;++i) {
    Token &token=group.tokens[i]; Slot &slot=s->slots[token.slot];
    --slot.pins; if(token.write) slot.writer=false; else --slot.readers;
  }
  group.count=0;
}
// @ref LLP 0001.009#21-scoped-page-access-and-retained-cursors — validate the complete request before lending views.
ps_error reserve(ps_store *s,const Request *requests,unsigned count,Group &group) {
  group.count=0; ++s->env->reservations;
  if(count>SLOTS) return PS_CAPACITY;
  for(unsigned i=0;i<count;++i) for(unsigned j=0;j<i;++j)
    if(requests[i].page==requests[j].page && (requests[i].write || requests[j].write) && !bug(s->env,"alias")) return PS_ALIAS;
  for(unsigned i=0;i<count;++i) {
    unsigned index=0; ps_error r=load(s,requests[i],index);
    if(r!=PS_OK) { unreserve(s,group); return r; }
    Slot &slot=s->slots[index];
    if((slot.writer || (requests[i].write && slot.readers)) && !bug(s->env,"alias")) { unreserve(s,group); return PS_ALIAS; }
    ++slot.pins; if(requests[i].write) slot.writer=true; else ++slot.readers;
    group.tokens[group.count++]={index,requests[i].page,slot.generation,requests[i].write};
  }
  return PS_OK;
}
ps_error view(ps_store *s,const Token &token,unsigned char *&p) {
  Slot &slot=s->slots[token.slot];
  if(!bug(s->env,"stale-slot") && (!slot.valid || slot.page!=token.page || slot.generation!=token.generation || !slot.pins)) return PS_STALE;
  p=slot.bytes; return PS_OK;
}
using GroupFn=ps_error (*)(ps_store *,Group &,void *);
ps_error callback_access(ps_store *s,const Request *requests,unsigned count,GroupFn fn,void *context) {
  Group group{}; ps_error r=reserve(s,requests,count,group); if(r!=PS_OK) return r;
  r=fn(s,group,context); unreserve(s,group); return r;
}
struct ScopedAccess {
  ps_store *store; Group group{}; ps_error error;
  ScopedAccess(ps_store *s,const Request *r,unsigned n):store(s),error(reserve(s,r,n,group)) {}
  ~ScopedAccess() { unreserve(store,group); }
};
ps_error access(ps_store *s,const Request *requests,unsigned count,GroupFn fn,void *context) {
  if(s->style==PS_CALLBACK) return callback_access(s,requests,count,fn,context);
  if(s->style==PS_SCOPED) { ScopedAccess scope(s,requests,count); return scope.error==PS_OK?fn(s,scope.group,context):scope.error; }
  Group group{}; ps_error r=reserve(s,requests,count,group); if(r==PS_OK) r=fn(s,group,context); unreserve(s,group); return r;
}
ps_error enter(ps_store *s,bool writing=false) {
  if(!s || !s->initialized) return PS_STATE;
  if(s->busy) return PS_REENTRY;
  if(s->uncertain || s->poisoned) return PS_STATE;
  if(writing && !s->transaction) return PS_STATE;
  return PS_OK;
}
void invalidate(ps_store *s) { for(Slot &slot:s->slots) { slot.valid=false; slot.dirty=false; } }
void meta_bytes(ps_store *s,unsigned char *p) {
  std::memset(p,0,PAGE); std::memcpy(p,"FPGSTORE",8); put32(p+8,1); put32(p+12,s->pages); put32(p+16,s->records); put64(p+24,s->epoch); seal(p);
}
ps_error parse_meta(ps_store *s,const unsigned char *p,uint64_t size) {
  if(size<PAGE*3 || size>PAGE*MAX_PAGES || size%PAGE || std::memcmp(p,"FPGSTORE",8) || get32(p+8)!=1 || get64(p+504)!=hash(p,504)) return PS_FORMAT;
  for(unsigned i=20;i<24;++i) if(p[i]) return PS_FORMAT;
  for(unsigned i=32;i<504;++i) if(p[i]) return PS_FORMAT;
  s->pages=get32(p+12); s->records=get32(p+16); s->epoch=get64(p+24);
  if(s->pages!=size/PAGE || s->records>RECORDS*(s->pages-2)) return PS_FORMAT;
  return PS_OK;
}
ps_error clear_journal(ps_store *s) {
  ps_error r=truncate_file(s->env,s->journal,"journal",0,"journal-clear"); if(r!=PS_OK) return r;
  return sync_file(s->env,s->journal,"journal","journal-clear-sync");
}
ps_error restore(ps_store *s) {
  ps_error r=write_file(s->env,s->db,"db",s->snapshot,s->snapshot_size,0,"restore-write");
  s->env->recovery_copy_bytes+=s->snapshot_size;
  if(r!=PS_OK) return r;
  r=truncate_file(s->env,s->db,"db",s->snapshot_size,"restore-truncate"); if(r!=PS_OK) return r;
  r=sync_file(s->env,s->db,"db","restore-sync"); if(r!=PS_OK) return r;
  r=clear_journal(s); if(r!=PS_OK) return r;
  return parse_meta(s,s->snapshot,s->snapshot_size);
}
ps_error recover(ps_store *s) {
  uint64_t n=0; ps_error r=file_size(s->env,s->journal,"journal",n); if(r!=PS_OK || !n) return r;
  s->journal_pending=true; unsigned char header[64]{};
  if(n>=64) { r=read_file(s->env,s->journal,"journal",header,64,0,"recovery-header-read"); if(r!=PS_OK) return r; }
  uint64_t bytes=get64(header+8);
  bool published=n>=64 && !std::memcmp(header,"FJNL0001",8) && get64(header+56)==hash(header,56);
  if(!published) { r=clear_journal(s); if(r==PS_OK) s->journal_pending=false; return r; }
  if(bytes<3*PAGE || bytes>MAX_PAGES*PAGE || bytes%PAGE) return PS_FORMAT;
  for(unsigned i=24;i<56;++i) if(header[i]) return PS_FORMAT;
  if(n!=64+bytes) return PS_FORMAT;
  r=read_file(s->env,s->journal,"journal",s->snapshot,size_t(bytes),64,"recovery-body-read"); if(r!=PS_OK) return r;
  if(get64(header+16)!=hash(s->snapshot,size_t(bytes))) return PS_FORMAT;
  s->snapshot_size=size_t(bytes); s->snapshot_valid=true;
  r=restore(s); if(r==PS_OK) { s->journal_pending=false; s->snapshot_valid=false; }
  return r;
}
struct Find { uint64_t key; unsigned leaf,index; uint64_t max; };
ps_error find_fn(ps_store *s,Group &group,void *context) {
  Find &f=*static_cast<Find *>(context); unsigned char *p=nullptr; ps_error r=view(s,group.tokens[0],p); if(r!=PS_OK) return r;
  unsigned n=get16(p+2),i=0; while(i+1<n && f.key>get64(p+16+16*i)) ++i;
  f.leaf=get32(p+24+16*i); f.index=i; f.max=get64(p+16+16*i); return PS_OK;
}
ps_error find(ps_store *s,uint64_t key,Find &f) { f.key=key; Request request{1,false,false}; return access(s,&request,1,find_fn,&f); }
struct Read { uint64_t key,value; bool next; uint64_t found_key; };
ps_error read_fn(ps_store *s,Group &g,void *context) {
  Read &f=*static_cast<Read *>(context); unsigned char *p=nullptr; ps_error r=view(s,g.tokens[0],p); if(r!=PS_OK) return r;
  unsigned n=get16(p+2); for(unsigned i=0;i<n;++i) { uint64_t k=get64(p+16+16*i); if((f.next && k>f.key)||(!f.next && k==f.key)) { f.found_key=k; f.value=get64(p+24+16*i); return PS_OK; } }
  return PS_NOT_FOUND;
}
struct Insert { uint64_t key,value; Find f; bool split,added; unsigned new_page; };
ps_error insert_fn(ps_store *s,Group &g,void *context) {
  Insert &in=*static_cast<Insert *>(context); unsigned char *root=nullptr,*left=nullptr,*right=nullptr;
  ps_error r=view(s,g.tokens[0],root); if(r!=PS_OK) return r;
  r=view(s,g.tokens[1],left); if(r!=PS_OK) return r;
  unsigned n=get16(left+2),pos=0; while(pos<n && get64(left+16+16*pos)<in.key) ++pos;
  if(pos<n && get64(left+16+16*pos)==in.key) { put64(left+24+16*pos,in.value); s->slots[g.tokens[1].slot].dirty=true; return PS_OK; }
  if(n==RECORDS && !in.split) return PS_CAPACITY;
  if(in.split) { r=view(s,g.tokens[2],right); if(r!=PS_OK) return r; }
  uint64_t keys[RECORDS+1],values[RECORDS+1];
  for(unsigned i=0,j=0;i<n+1;++i) { if(i==pos) { keys[i]=in.key; values[i]=in.value; } else { keys[i]=get64(left+16+16*j); values[i]=get64(left+24+16*j); ++j; } }
  s->env->algorithm_record_copy_bytes+=uint64_t(n+1)*16;
  in.added=true;
  if(!in.split) {
    put16(left+2,n+1); for(unsigned i=0;i<n+1;++i) { put64(left+16+16*i,keys[i]); put64(left+24+16*i,values[i]); }
    put64(root+16+16*in.f.index,keys[n]);
  } else {
    unsigned middle=(n+1)/2, root_n=get16(root+2),old_next=get32(left+4);
    std::memset(left,0,PAGE); std::memset(right,0,PAGE);
    put16(left,1); put16(left+2,middle); put32(left+4,in.new_page);
    put16(right,1); put16(right+2,n+1-middle); put32(right+4,old_next);
    for(unsigned i=0;i<middle;++i) { put64(left+16+16*i,keys[i]); put64(left+24+16*i,values[i]); }
    for(unsigned i=middle;i<n+1;++i) { put64(right+16+16*(i-middle),keys[i]); put64(right+24+16*(i-middle),values[i]); }
    std::memmove(root+16+16*(in.f.index+2),root+16+16*(in.f.index+1),16*(root_n-in.f.index-1));
    put64(root+16+16*in.f.index,keys[middle-1]); put64(root+16+16*(in.f.index+1),keys[n]);
    put32(root+24+16*(in.f.index+1),in.new_page); put32(root+28+16*(in.f.index+1),0); put16(root+2,root_n+1);
    s->slots[g.tokens[2].slot].dirty=true; ++s->pages; ++s->env->splits;
  }
  s->slots[g.tokens[0].slot].dirty=true; s->slots[g.tokens[1].slot].dirty=true; ++s->records;
  return PS_OK;
}
struct LeafInfo { unsigned n; bool exists; };
ps_error leaf_info_fn(ps_store *s,Group &g,void *context) {
  auto &in=*static_cast<Insert *>(context); unsigned char *p=nullptr; ps_error r=view(s,g.tokens[0],p); if(r!=PS_OK) return r;
  unsigned n=get16(p+2); in.split=n==RECORDS;
  for(unsigned i=0;i<n;++i) if(get64(p+16+16*i)==in.key) in.split=false;
  return PS_OK;
}
ps_error verify_tree(ps_store *s) {
  unsigned char root[PAGE],leaf[PAGE]; ps_error r=read_file(s->env,s->db,"db",root,PAGE,PAGE,"verify-root-read"); if(r!=PS_OK) return r;
  r=page_valid(s,root,1); if(r!=PS_OK) return r;
  bool seen[MAX_PAGES]{}; unsigned total=0; uint64_t previous=0; bool any=false;
  unsigned count=get16(root+2); if(count!=s->pages-2) return PS_FORMAT;
  for(unsigned i=0;i<count;++i) {
    unsigned id=get32(root+24+16*i); if(seen[id]) return PS_FORMAT; seen[id]=true;
    r=read_file(s->env,s->db,"db",leaf,PAGE,uint64_t(id)*PAGE,"verify-leaf-read"); if(r!=PS_OK) return r;
    r=page_valid(s,leaf,id); if(r!=PS_OK) return r;
    unsigned n=get16(leaf+2); if(!n && (count!=1 || s->records)) return PS_FORMAT;
    uint64_t maximum=n?get64(leaf+16+16*(n-1)):0;
    if(get64(root+16+16*i)!=maximum || (n && any && get64(leaf+16)<=previous)) return PS_FORMAT;
    if(get32(leaf+4)!=(i+1<count?get32(root+24+16*(i+1)):0)) return PS_FORMAT;
    if(n) { any=true; previous=maximum; } total+=n;
  }
  return total==s->records?PS_OK:PS_FORMAT;
}
}
extern "C" {
void ps_env_init(ps_env *env) { std::memset(env,0,sizeof(*env)); }
const char *ps_error_name(ps_error e) {
  static const char *const names[]={"OK","IO","OOM","FORMAT","CAPACITY","BUSY","STALE","ALIAS","REENTRY","STATE","NOT_FOUND"};
  return unsigned(e)<sizeof(names)/sizeof(names[0])?names[e]:"UNKNOWN";
}
ps_error ps_open(ps_env *env,const char *directory,int create,ps_style style,ps_store **out) {
  *out=nullptr; auto *s=static_cast<ps_store *>(allocate(env,sizeof(ps_store),"store-allocate")); if(!s) return PS_OOM;
  std::memset(s,0,sizeof(*s)); s->env=env; s->db=s->journal=s->dir=-1; s->style=style; s->serial=1; *out=s;
  s->snapshot=static_cast<unsigned char *>(allocate(env,MAX_PAGES*PAGE,"recovery-reserve-allocate")); if(!s->snapshot) return PS_OOM;
  char path[4096]; size_t len=std::strlen(directory); if(len+16>=sizeof(path)) return PS_CAPACITY;
  s->dir=open_file(env,directory,O_RDONLY|O_DIRECTORY,"dir","directory-open"); if(s->dir<0) return PS_IO;
  std::snprintf(path,sizeof(path),"%s/store.db",directory);
  s->db=open_file(env,path,O_RDWR|(create?(O_CREAT|O_EXCL):0),"db","database-open"); if(s->db<0) return PS_IO;
  std::snprintf(path,sizeof(path),"%s/store.journal",directory);
  s->journal=open_file(env,path,O_RDWR|(create?(O_CREAT|O_EXCL):0),"journal","journal-open"); if(s->journal<0) return PS_IO;
  ps_error r;
  if(create) {
    s->pages=3; unsigned char pages[3*PAGE]{}; meta_bytes(s,pages);
    put16(pages+PAGE,2); put16(pages+PAGE+2,1); put32(pages+PAGE+24,2); seal(pages+PAGE);
    put16(pages+2*PAGE,1); seal(pages+2*PAGE);
    r=write_file(env,s->db,"db",pages,sizeof(pages),0,"create-write"); if(r!=PS_OK) return r;
    r=sync_file(env,s->db,"db","create-db-sync"); if(r!=PS_OK) return r;
    r=sync_file(env,s->journal,"journal","create-journal-sync"); if(r!=PS_OK) return r;
    r=sync_file(env,s->dir,"dir","create-directory-sync"); if(r!=PS_OK) return r;
  } else { r=recover(s); if(r!=PS_OK) return r; }
  uint64_t size=0; r=file_size(env,s->db,"db",size); if(r!=PS_OK) return r;
  if(size<PAGE*3 || size>PAGE*MAX_PAGES || size%PAGE) return PS_FORMAT;
  unsigned char meta[PAGE]; r=read_file(env,s->db,"db",meta,PAGE,0,"metadata-read"); if(r!=PS_OK) return r;
  r=parse_meta(s,meta,size); if(r!=PS_OK) return r;
  r=verify_tree(s); if(r!=PS_OK) return r;
  s->initialized=true; return PS_OK;
}
ps_error ps_begin(ps_store *s) {
  ps_error r=enter(s); if(r!=PS_OK) return r;
  if(s->transaction || s->journal_pending || s->serial==UINT64_MAX) return PS_STATE;
  s->snapshot_size=s->pages*PAGE;
  r=read_file(s->env,s->db,"db",s->snapshot,s->snapshot_size,0,"begin-snapshot-read"); if(r!=PS_OK) return r;
  s->snapshot_valid=true; s->journal_pending=true; s->transaction=true; ++s->serial;
  r=truncate_file(s->env,s->journal,"journal",0,"begin-journal-truncate"); if(r!=PS_OK) { s->poisoned=true; return r; }
  r=write_file(s->env,s->journal,"journal",s->snapshot,s->snapshot_size,64,"journal-body-write"); s->env->journal_copy_bytes+=s->snapshot_size;
  if(r!=PS_OK) { s->poisoned=true; return r; }
  // The body barrier prevents a complete header persisting above a torn snapshot.
  r=sync_file(s->env,s->journal,"journal","journal-body-sync"); if(r!=PS_OK) { s->poisoned=true; return r; }
  unsigned char header[64]{}; std::memcpy(header,"FJNL0001",8); put64(header+8,s->snapshot_size); put64(header+16,hash(s->snapshot,s->snapshot_size)); put64(header+56,hash(header,56));
  r=write_file(s->env,s->journal,"journal",header,64,0,"journal-header-write"); if(r!=PS_OK) { s->poisoned=true; return r; }
  if(!bug(s->env,"missing-journal-sync")) r=sync_file(s->env,s->journal,"journal","journal-publish-sync");
  if(r!=PS_OK) s->poisoned=true;
  return r;
}
ps_error ps_insert(ps_store *s,uint64_t key,uint64_t value) {
  ps_error r=enter(s,true); if(r!=PS_OK) return r;
  Insert in{}; in.key=key; in.value=value; r=find(s,key,in.f); if(r!=PS_OK) { s->poisoned=true; return r; }
  Request child{in.f.leaf,false,false}; r=access(s,&child,1,leaf_info_fn,&in); if(r!=PS_OK) { s->poisoned=true; return r; }
  if(in.split && s->pages==MAX_PAGES) return PS_CAPACITY;
  in.new_page=s->pages;
  Request requests[3]={{1,true,false},{in.f.leaf,true,false},{in.new_page,true,true}};
  r=access(s,requests,in.split?3:2,insert_fn,&in); if(r!=PS_OK) s->poisoned=true;
  return r;
}
ps_error ps_lookup(ps_store *s,uint64_t key,uint64_t *value) {
  ps_error r=enter(s); if(r!=PS_OK) return r;
  Find f{}; r=find(s,key,f); if(r!=PS_OK) return r;
  Read in{key,0,false,0}; Request request{f.leaf,false,false}; r=access(s,&request,1,read_fn,&in); if(r==PS_OK) *value=in.value; return r;
}
ps_error ps_cursor_open(ps_store *s,ps_cursor *cursor) {
  ps_error r=enter(s); if(r!=PS_OK) return r;
  cursor->owner=s; cursor->serial=s->serial; cursor->last=0; cursor->started=0; cursor->live=1; ++s->cursors; return PS_OK;
}
ps_error ps_cursor_next(ps_cursor *cursor,uint64_t *key,uint64_t *value) {
  if(!cursor || !cursor->live) return PS_STALE;
  ps_store *s=cursor->owner; ps_error r=enter(s); if(r!=PS_OK) return r;
  if(cursor->serial!=s->serial) return PS_STALE;
  if(cursor->started && cursor->last==UINT64_MAX) return PS_NOT_FOUND;
  Find f{}; uint64_t seek=cursor->started?cursor->last+1:0; r=find(s,seek,f); if(r!=PS_OK) return r;
  Read in{seek,0,false,0};
  // Logical cursors re-seek root+leaf after every edit; they never retain a slot or record offset.
  Request request{f.leaf,false,false};
  struct Next { uint64_t seek,key,value; } next{seek,0,0};
  auto next_fn=[](ps_store *store,Group &g,void *ctx)->ps_error {
    auto &n=*static_cast<Next *>(ctx); unsigned char *p=nullptr; ps_error error=view(store,g.tokens[0],p); if(error!=PS_OK) return error;
    for(unsigned i=0;i<get16(p+2);++i) if(get64(p+16+16*i)>=n.seek) { n.key=get64(p+16+16*i); n.value=get64(p+24+16*i); return PS_OK; }
    return PS_NOT_FOUND;
  };
  (void)in; r=access(s,&request,1,next_fn,&next);
  if(r==PS_OK) { cursor->last=next.key; cursor->started=1; *key=next.key; *value=next.value; } return r;
}
void ps_cursor_close(ps_cursor *cursor) { if(cursor && cursor->live) { --cursor->owner->cursors; cursor->live=0; } }
ps_error ps_scan(ps_store *s,ps_row_fn callback,void *context) {
  ps_error r=enter(s); if(r!=PS_OK) return r;
  ps_cursor cursor{}; r=ps_cursor_open(s,&cursor); if(r!=PS_OK) return r;
  uint64_t key=0,value=0;
  while((r=ps_cursor_next(&cursor,&key,&value))==PS_OK) { s->busy=true; r=callback(context,key,value); s->busy=false; if(r!=PS_OK) break; }
  ps_cursor_close(&cursor); return r==PS_NOT_FOUND?PS_OK:r;
}
ps_error ps_commit(ps_store *s) {
  ps_error r=enter(s,true); if(r!=PS_OK) return r;
  if(s->cursors) return PS_BUSY;
  for(Slot &slot:s->slots) if(slot.pins) return PS_BUSY;
  if(s->epoch==UINT64_MAX || s->serial==UINT64_MAX) return PS_CAPACITY;
  ++s->epoch;
  for(Slot &slot:s->slots) { r=flush(s,slot); if(r!=PS_OK) return r; }
  unsigned char meta[PAGE]; meta_bytes(s,meta);
  r=write_file(s->env,s->db,"db",meta,PAGE,0,"commit-metadata-write"); if(r!=PS_OK) { s->poisoned=true; return r; }
  r=truncate_file(s->env,s->db,"db",s->pages*PAGE,"commit-db-truncate"); if(r!=PS_OK) { s->poisoned=true; return r; }
  if(!bug(s->env,"missing-db-sync")) r=sync_file(s->env,s->db,"db","commit-db-sync");
  if(r!=PS_OK) { s->poisoned=true; return r; }
  // Once clearing starts, empty journal persistence may have committed the new DB.
  // Undoing from RAM here would expose unjournaled old/new mixtures on a second crash.
  s->uncertain=true;
  r=clear_journal(s); if(r!=PS_OK) return r;
  s->uncertain=false;
  s->transaction=false; s->journal_pending=false; s->snapshot_valid=false; ++s->serial;
  event(s->env,"ack","db","commit-ack",true,0,0,nullptr,true); return PS_OK;
}
ps_error ps_rollback(ps_store *s) {
  if(!s) return PS_STATE; if(s->busy) return PS_REENTRY; if(s->uncertain && !bug(s->env,"rollback-after-uncertain-clear")) return PS_STATE;
  if(s->cursors) return PS_BUSY;
  for(Slot &slot:s->slots) if(slot.pins) return PS_BUSY;
  if(!s->transaction && !s->journal_pending) return PS_STATE;
  // A failed restore may have made old bytes durable and cleared its journal.
  // Discard dirty transaction pages before I/O so no later lookup can flush them.
  invalidate(s); s->poisoned=true;
  ps_error r;
  if(s->snapshot_valid) r=restore(s); else r=recover(s);
  if(r!=PS_OK) return r;
  invalidate(s); s->transaction=false; s->poisoned=false; s->journal_pending=false; s->snapshot_valid=false;
  if(s->serial==UINT64_MAX) return PS_CAPACITY; ++s->serial; return PS_OK;
}
ps_error ps_close(ps_store **pointer) {
  if(!pointer || !*pointer) return PS_OK; ps_store *s=*pointer;
  if(s->busy) return PS_REENTRY; if(s->cursors) return PS_BUSY;
  for(Slot &slot:s->slots) if(slot.pins) return PS_BUSY;
  if(s->initialized && (!s->uncertain || bug(s->env,"rollback-after-uncertain-clear")) && (s->transaction || s->journal_pending)) { ps_error r=ps_rollback(s); if(r!=PS_OK) return r; }
  ps_error first=PS_OK,r;
  r=close_file(s->env,s->journal,"journal"); if(r!=PS_OK) first=r;
  r=close_file(s->env,s->db,"db"); if(r!=PS_OK && first==PS_OK) first=r;
  r=close_file(s->env,s->dir,"dir"); if(r!=PS_OK && first==PS_OK) first=r;
  if(first!=PS_OK) return first;
  ps_env *env=s->env; release(env,s->snapshot,MAX_PAGES*PAGE); release(env,s,sizeof(*s)); *pointer=nullptr; return PS_OK;
}
int ps_tx_state(const ps_store *s) { return !s?0:s->uncertain?3:s->poisoned?2:s->transaction?1:0; }
ps_error ps_access_selftest(ps_store *s,unsigned *passed,unsigned *failed) {
  *passed=*failed=0; auto check=[&](bool ok) { if(ok) ++*passed; else ++*failed; };
  Request aliases[2]={{1,true,false},{1,true,false}}; Group group{};
  ps_error r=reserve(s,aliases,2,group); check(r==PS_ALIAS && group.count==0); if(r==PS_OK) unreserve(s,group);
  Request one{1,false,false}; r=reserve(s,&one,1,group); if(r!=PS_OK) return r;
  Token stale=group.tokens[0]; ps_store *copy=s; check(ps_close(&copy)==PS_BUSY && copy==s); unreserve(s,group);
  unsigned char *p=nullptr; check(view(s,stale,p)==PS_STALE);
  for(unsigned id=2;id<s->pages;++id) { Request req{id,false,false}; r=reserve(s,&req,1,group); if(r!=PS_OK) return r; unreserve(s,group); }
  check(view(s,stale,p)==PS_STALE);
  // Acquiring an impossible fourth slot must unwind only this group's acquisitions.
  Request held[3]={{1,false,false},{2,false,false},{3,false,false}};
  if(s->pages>4) {
    r=reserve(s,held,3,group); if(r!=PS_OK) return r;
    Group partial{}; Request impossible[2]={{1,false,false},{4,false,false}};
    r=reserve(s,impossible,2,partial); check(r==PS_CAPACITY && partial.count==0);
    unsigned pins=0; for(Slot &slot:s->slots) pins+=slot.pins; check(pins==3); unreserve(s,group);
  }
  ps_cursor cursor{}; r=ps_cursor_open(s,&cursor); if(r!=PS_OK) return r;
  copy=s; check(ps_close(&copy)==PS_BUSY && copy==s); ps_cursor_close(&cursor);
  struct Reenter { ps_store *store; bool seen; } re{s,false};
  auto callback=[](void *context,uint64_t,uint64_t)->ps_error {
    auto &state=*static_cast<Reenter *>(context); uint64_t value=0; state.seen=ps_lookup(state.store,0,&value)==PS_REENTRY; return PS_NOT_FOUND;
  };
  r=ps_scan(s,callback,&re); check(r==PS_OK && re.seen);
  return *failed?PS_STATE:PS_OK;
}
}
