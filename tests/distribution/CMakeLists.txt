cmake_minimum_required(VERSION 3.16)
project(portolan_c_distribution_smoke C)

find_package(PortolanC CONFIG REQUIRED)
add_executable(portolan-cmake-smoke ../smoke.c)
target_compile_features(portolan-cmake-smoke PRIVATE c_std_11)
target_compile_options(portolan-cmake-smoke PRIVATE -Wall -Wextra -Werror)
target_link_libraries(portolan-cmake-smoke PRIVATE Portolan::C)
