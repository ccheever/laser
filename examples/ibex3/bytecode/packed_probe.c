
// @ref LLP 0046.044.009#revision — call the timed adapter without
// observation. The harness replaces the final jump with a constant.
int main(int argc,char **argv) {
    if (argc!=2) return 1;
    uint32_t g[]={UINT32_MAX,UINT32_MAX,0,0}, e[]={0,0};
    uint64_t cols[4][2]={{0}};
    const void *ptr[]={g,e,cols[0],cols[1],cols[2],cols[3]};
    uint64_t v[]={4,0,1,1,1,1,1};
    int test=atoi(argv[1]);
    if (test>0 && test<=4) {
        v[test+1]=test%2?0:2;
        expected="row extent";
    } else if (test==5) {
        v[0]=3;
        expected="row extent";
    } else if (test==12) {
        // A writer can only supply pairs. If bypassed, an odd length
        // must select the pre-touch exit with its bounded demand.
        v[1]=1;
    } else if (test==11) {
        ptr[4]=ptr[2];
        expected="edit overlap";
    } else if (test==10) {
        ptr[2]=(const char *)ptr[2]+1;
        expected="view extent";
    } else if (test==9) {
        v[0]+=1ULL<<32;
        expected="view count";
    } else if (test==8) {
        v[2]+=1ULL<<61;
        expected="view count";
    } else if (test==6 || test==7) {
        ptr[5]=ptr[test==6?2:4];
        expected="edit overlap";
    }
    memcpy(roots,ptr,sizeof roots);
    if (test==13) {
        ptr[2]=roots[3]; ptr[3]=roots[2];
        expected="unexpected loan";
    }
    memcpy(lengths,v,sizeof lengths);
    ready=1;
    budget=1;
    if (laser_inner(v,ptr)!=17) return 1;
    return test==12 ? demand!=sizeof required/4 : test!=0;
}
