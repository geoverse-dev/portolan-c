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
#define PTL_DOMAIN_ERROR 4
#define PTL_OPERATION_PUT 1
#define PTL_OPERATION_DELETE 2
typedef struct ptl_catalog ptl_catalog;
typedef struct ptl_graph ptl_graph;
typedef struct ptl_editor ptl_editor;
typedef struct ptl_write_plan ptl_write_plan;
uint32_t ptl_abi_version(void);
/* UTF-8 JSON request; borrowed for call. Output is owned by library.
 * PTL_OK means response available, not domain success. Inspect status.
 * On failure *out is NULL. Never use free() on output. */
int32_t ptl_execute(const char *request, char **out);
void ptl_string_free(char *p);
/* Opaque handles are owned by the caller and must be freed once. */
int32_t ptl_catalog_open(const char *uri, ptl_catalog **out);
int32_t ptl_catalog_id(const ptl_catalog *catalog, char **out);
int32_t ptl_catalog_document_json(const ptl_catalog *catalog, char **out);
void ptl_catalog_free(ptl_catalog *catalog);

int32_t ptl_graph_from_json(const char *json, ptl_graph **out);
void ptl_graph_free(ptl_graph *graph);
int32_t ptl_editor_new(const ptl_graph *graph, ptl_editor **out);
int32_t ptl_editor_set_field_json(ptl_editor *editor, const char *key,
                                  const char *field, const char *value_json);
int32_t ptl_editor_build(const ptl_editor *editor, ptl_graph **out);
void ptl_editor_free(ptl_editor *editor);

int32_t ptl_write_plan_create(const ptl_graph *graph,
                              const char *prior_managed_keys_json,
                              const char *key_prefix, ptl_write_plan **out);
uint64_t ptl_write_plan_len(const ptl_write_plan *plan);
int32_t ptl_write_plan_operation(const ptl_write_plan *plan, uint64_t index,
                                 int32_t *kind, char **key, char **content);
void ptl_write_plan_free(ptl_write_plan *plan);
#ifdef __cplusplus
}
#endif
#endif
