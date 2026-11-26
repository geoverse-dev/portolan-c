#ifndef PORTOLAN_H
#define PORTOLAN_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
#define PTL_ABI_VERSION 1u
#define PTL_OK 0
#define PTL_INVALID_ARGUMENT 1
#define PTL_ENCODING_ERROR 2
#define PTL_INTERNAL_PANIC 3
uint32_t ptl_abi_version(void);
/* UTF-8 JSON request; borrowed for call. Output is owned by library.
 * PTL_OK means response available, not domain success. Inspect status.
 * On failure *out is NULL. Never use free() on output. */
int32_t ptl_execute(const char *request, char **out);
void ptl_string_free(char *p);
#ifdef __cplusplus
}
#endif
#endif
