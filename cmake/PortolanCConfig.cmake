get_filename_component(_PORTOLAN_C_PREFIX "${CMAKE_CURRENT_LIST_DIR}/../../.." ABSOLUTE)

if(NOT TARGET Portolan::C)
  add_library(Portolan::C SHARED IMPORTED)
  set_target_properties(Portolan::C PROPERTIES
    IMPORTED_LOCATION "${_PORTOLAN_C_PREFIX}/lib/libportolan_c.so"
    INTERFACE_INCLUDE_DIRECTORIES "${_PORTOLAN_C_PREFIX}/include"
  )
endif()

if(NOT TARGET Portolan::CStatic)
  add_library(Portolan::CStatic STATIC IMPORTED)
  set_target_properties(Portolan::CStatic PROPERTIES
    IMPORTED_LOCATION "${_PORTOLAN_C_PREFIX}/lib/libportolan_c.a"
    INTERFACE_INCLUDE_DIRECTORIES "${_PORTOLAN_C_PREFIX}/include"
    INTERFACE_LINK_LIBRARIES "${CMAKE_DL_LIBS};pthread;m"
  )
endif()

unset(_PORTOLAN_C_PREFIX)
