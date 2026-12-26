#include "portolan.h"
#include <assert.h>
#include <stddef.h>
#include <string.h>
int main(void){
 char *out=NULL;
 assert(ptl_abi_version()==PTL_ABI_VERSION);
 assert(ptl_execute(NULL,&out)==PTL_INVALID_ARGUMENT && !out);
 assert(ptl_execute("{}",NULL)==PTL_INVALID_ARGUMENT);
 assert(ptl_execute("{",&out)==PTL_OK && strstr(out,"INVALID_REQUEST"));ptl_string_free(out);
 assert(ptl_execute("{\"protocol_version\":\"1\",\"profile_version\":\"1.3\",\"operation\":\"plan_write\",\"input\":{\"spec_version\":\"0.3.0\",\"documents\":[{\"key\":\"catalog.json\",\"document\":{\"type\":\"Catalog\",\"id\":\"demo\",\"stac_version\":\"1.1.0\",\"title\":\"Demo\",\"description\":\"Demo\"}}],\"documentation\":[{\"owner_key\":\"catalog.json\",\"key\":\"README.md\",\"rel\":\"describedby\",\"content\":\"# Demo\\n\"},{\"owner_key\":\"catalog.json\",\"key\":\"AGENTS.md\",\"rel\":\"agents\",\"content\":\"# Agents\\n\"}]}}",&out)==PTL_OK);
 assert(strstr(out,"\"status\":\"ok\"") && strstr(out,"catalog.json"));ptl_string_free(out);ptl_string_free(NULL);return 0;
}
