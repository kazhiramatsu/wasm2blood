// exported entry points around the unmodified cJSON library
#include "cJSON.h"
#include <stdlib.h>
#include <string.h>
static unsigned walk(const cJSON *n){ unsigned h=2166136261u; for(;n;n=n->next){ h=(h^(unsigned)n->type)*16777619u; if(n->string) for(const char*p=n->string;*p;p++) h=(h^(unsigned char)*p)*16777619u; if(n->valuestring) for(const char*p=n->valuestring;*p;p++) h=(h^(unsigned char)*p)*16777619u; h=(h^(unsigned)n->valueint)*16777619u; if(n->child) h=(h^walk(n->child))*16777619u; } return h; }
__attribute__((export_name("buf"))) void* buf(int n){ return malloc(n); }
__attribute__((export_name("parse"))) cJSON* parse(const char*s,int n){ return cJSON_ParseWithLength(s,n); }
__attribute__((export_name("sum"))) unsigned sum(cJSON*r){ return walk(r); }
__attribute__((export_name("del"))) void del(cJSON*r){ cJSON_Delete(r); }
__attribute__((export_name("print"))) int print(cJSON*r){ char*p=cJSON_PrintUnformatted(r); unsigned h=2166136261u; if(!p) return 0; for(char*q=p;*q;q++) h=(h^(unsigned char)*q)*16777619u; cJSON_free(p); return (int)h; }
__attribute__((export_name("w_malloc"))) void* w_malloc(size_t n){ return malloc(n); }
__attribute__((export_name("w_free"))) void w_free(void*p){ free(p); }
__attribute__((export_name("w_realloc"))) void* w_realloc(void*p,size_t n){ return realloc(p,n); }
__attribute__((export_name("w_calloc"))) void* w_calloc(size_t a,size_t b){ return calloc(a,b); }
