#include "decode_common.h"
#include "prefill_reference.h"
int main(int argc,char**argv){@autoreleasepool{
    if(argc<3){fprintf(stderr,"usage: prefill-reference fixture DIR | verify EXPORT [BK] [--corrupt]\n");return 2;}
    prefill::Fixture f;
    if(std::string(argv[1])=="fixture"){f.reference();f.save(argv[2]);emit(@{@"kind":@"prefill_fixture",@"M":@512,@"reference":@"ascending fp32 FMA; exact q4b32; full causal stable softmax",@"weights":@"identical decode fixture seed and generation order"});}
    else {bool corrupt=false,flash=false;for(int i=4;i<argc;i++){corrupt|=std::string(argv[i])=="--corrupt";flash|=std::string(argv[i])=="--flash";}prefill::verify(f,argv[2],argc>3?atoi(argv[3]):64,corrupt,flash);}
}}
