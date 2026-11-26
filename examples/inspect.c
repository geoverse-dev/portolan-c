#include "portolan.h"
#include <stdio.h>
int main(void){char *out=NULL;int rc=ptl_execute("{\"protocol_version\":\"1\",\"operation\":\"inspect\",\"uri\":\"file:///tmp/catalog.json\"}",&out);if(rc)return rc;puts(out);ptl_string_free(out);return 0;}
