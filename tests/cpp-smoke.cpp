#include "portolan.h"
#include <cassert>

int main() {
    char *response = nullptr;
    assert(ptl_abi_version() == PTL_ABI_VERSION);
    assert(ptl_execute("{\"protocol_version\":\"1\",\"operation\":\"document\",\"uri\":\"file:///missing.json\"}", &response) == PTL_OK);
    assert(response != nullptr);
    ptl_string_free(response);
    return 0;
}
