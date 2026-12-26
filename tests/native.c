#include "portolan.h"
#include <assert.h>
#include <stddef.h>
#include <string.h>

int main(void) {
    const char *graph_json =
        "{\"spec_version\":\"0.3.0\",\"documents\":[{\"key\":\"catalog.json\","
        "\"document\":{\"type\":\"Catalog\",\"stac_version\":\"1.1.0\","
        "\"id\":\"demo\",\"title\":\"Demo\",\"description\":\"Demo\"}}],"
        "\"documentation\":[{\"owner_key\":\"catalog.json\",\"key\":\"README.md\","
        "\"rel\":\"describedby\",\"content\":\"# Demo\\n\"},{\"owner_key\":\"catalog.json\","
        "\"key\":\"AGENTS.md\",\"rel\":\"agents\",\"content\":\"# Agents\\n\"}]}";
    ptl_graph *graph = NULL;
    ptl_editor *editor = NULL;
    ptl_graph *edited = NULL;
    ptl_write_plan *plan = NULL;
    ptl_graph *invalid_graph = NULL;
    char *key = NULL;
    char *content = NULL;
    int32_t kind = 0;

    assert(ptl_graph_from_json(graph_json, &graph) == PTL_OK && graph);
    assert(ptl_editor_new(graph, &editor) == PTL_OK && editor);
    assert(ptl_editor_set_field_json(editor, "catalog.json", "title", "\"After\"") == PTL_OK);
    assert(ptl_editor_build(editor, &edited) == PTL_OK && edited);
    assert(ptl_write_plan_create(edited, "[\"old.json\"]", "", &plan) == PTL_OK && plan);
    assert(ptl_write_plan_len(plan) == 4);
    assert(ptl_write_plan_operation(plan, 0, &kind, &key, &content) == PTL_OK);
    assert(kind == PTL_OPERATION_PUT && key && content);
    assert(strcmp(key, "AGENTS.md") == 0);
    ptl_string_free(key);
    ptl_string_free(content);
    key = NULL;
    content = NULL;
    assert(ptl_write_plan_operation(plan, 2, &kind, &key, &content) == PTL_OK);
    assert(kind == PTL_OPERATION_PUT && strcmp(key, "catalog.json") == 0 && strstr(content, "After"));
    ptl_string_free(key);
    ptl_string_free(content);
    key = NULL;
    content = NULL;
    assert(ptl_write_plan_operation(plan, 3, &kind, &key, &content) == PTL_OK);
    assert(kind == PTL_OPERATION_DELETE && strcmp(key, "old.json") == 0 && content == NULL);
    ptl_string_free(key);

    assert(ptl_write_plan_operation(plan, 4, &kind, &key, &content) == PTL_INVALID_ARGUMENT);
    assert(ptl_graph_from_json("{}", &invalid_graph) == PTL_DOMAIN_ERROR && !invalid_graph);
    assert(ptl_editor_set_field_json(NULL, "x", "x", "null") == PTL_INVALID_ARGUMENT);

    ptl_write_plan_free(plan);
    ptl_graph_free(edited);
    ptl_editor_free(editor);
    ptl_graph_free(graph);
    ptl_write_plan_free(NULL);
    ptl_graph_free(NULL);
    ptl_editor_free(NULL);
    return 0;
}
