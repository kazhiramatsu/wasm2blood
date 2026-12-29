#include <stdlib.h>
#include <stdint.h>
#define N 4096
static unsigned char *P[N]; static unsigned Z[N]; static uint32_t s=1;
static uint32_t rnd(void){ s^=s<<13; s^=s>>17; s^=s<<5; return s; }
static unsigned pick(void){ unsigned r=rnd()%100; if(r<80) return rnd()%200; if(r<97) return rnd()%4000; return rnd()%200000; }
static unsigned char tag(unsigned i,unsigned k){ return (unsigned char)(i*31+k*7+(k>>8)); }
static void fill(unsigned i,unsigned from){ for(unsigned k=from;k<Z[i];k++) P[i][k]=tag(i,k); }
static unsigned check(unsigned i,unsigned n){ unsigned e=0; for(unsigned k=0;k<n;k++) e+=P[i][k]!=tag(i,k); return e; }
static unsigned long long live,peak;
__attribute__((export_name("stress"))) unsigned stress(int ops,int verify){ unsigned e=0;
 for(int o=0;o<ops;o++){ unsigned i=rnd()%N, r=rnd()%10;
  if(!P[i]){ unsigned n=pick(); if(r<2){ P[i]=calloc(n,1); if(P[i]&&verify) for(unsigned k=0;k<n;k++) e+=P[i][k]!=0; } else P[i]=malloc(n); if(!P[i]){e+=1000000;continue;} Z[i]=n; e+=n>=16&&((uintptr_t)P[i]&15)!=0; live+=n; if(verify) fill(i,0); else if(n) P[i][0]=tag(i,0); }
  else if(r<3){ unsigned n=pick(),m=n<Z[i]?n:Z[i]; unsigned char*q=realloc(P[i],n?n:1); if(!q){e+=1000000;continue;} P[i]=q; e+=n>=16&&((uintptr_t)q&15)!=0; live+=n; live-=Z[i]; if(verify) e+=check(i,m); Z[i]=n; if(verify) fill(i,m); else if(n) q[0]=tag(i,0); }
  else { if(verify) e+=check(i,Z[i]); free(P[i]); P[i]=0; live-=Z[i]; }
  if(live>peak) peak=live; }
 return e; }
__attribute__((export_name("peak_live"))) unsigned peak_live(void){ return (unsigned)peak; }
static void *Q[100000];
__attribute__((export_name("phase"))) unsigned phase(void){ unsigned e=0; for(unsigned z=32;z<=256;z+=32){ for(int i=0;i<100000;i++){ Q[i]=malloc(z); if(!Q[i]) return 999; *(unsigned*)Q[i]=i; } for(int i=0;i<100000;i++){ e+=*(unsigned*)Q[i]!=(unsigned)i; free(Q[i]); } } return e; }
static unsigned *Kp[9000]; static int kn;
__attribute__((export_name("pin"))) unsigned pin(void){ unsigned e=0; kn=0; for(int r=0;r<40;r++){ unsigned z=48+(r%4)*32; for(int i=0;i<100000;i++){ Q[i]=malloc(z); if(!Q[i]) return 999; for(unsigned k=0;k<z/4;k++) ((unsigned*)Q[i])[k]=r*100000+i; }
  for(int i=0;i<100000;i++){ if(i%500==7) Kp[kn++]=Q[i]; else { e+=((unsigned*)Q[i])[z/4-1]!=(unsigned)(r*100000+i); free(Q[i]); } } }
 for(int j=0;j<kn;j++){ int r=j/200; unsigned z=48+(r%4)*32; for(unsigned k=0;k<z/4;k++) e+=Kp[j][k]!=(unsigned)(r*100000+(j%200)*500+7); free(Kp[j]); } return e; }
/* Buffers that grow step by step, several alive at once, over and over: memory must settle. */
__attribute__((export_name("grow_buffers"))) unsigned grow_buffers(int rounds){ unsigned e=0; for(int r=0;r<rounds;r++){ unsigned char*b[3]={0,0,0}; for(unsigned n=64;n<=(1u<<20);n+=n/2+(rnd()%64)) for(int j=0;j<3;j++){ unsigned char*q=realloc(b[j],n); if(!q) return 999999; b[j]=q; if(n>64) e+=q[0]!=(unsigned char)(j+r); q[0]=(unsigned char)(j+r); q[n-1]=1; } for(int j=0;j<3;j++) free(b[j]); } return e; }
