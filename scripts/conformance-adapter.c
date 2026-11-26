#include "portolan.h"
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
int main(void) {
    size_t n=0, cap=4096; char *s=malloc(cap), *out=NULL; int c;
    if (!s) return 2;
    while ((c=getchar())!=EOF) {
        if(c==0){free(s);return 2;}
        if(n==cap-1){if(cap>SIZE_MAX/2){free(s);return 2;} cap*=2;char *p=realloc(s,cap);if(!p){free(s);return 2;}s=p;}
        s[n++]=(char)c;
    }
    if(ferror(stdin)){free(s);return 2;} s[n]=0;
    int rc=ptl_execute(s,&out);free(s);
    if(rc || !out) return 2;
    int failed=puts(out)==EOF;ptl_string_free(out);return failed?2:0;
}
