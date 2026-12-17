# An alternative to the Makefile:
#   cmake -S . -B build/cmake && cmake --build build/cmake && ctest --test-dir build/cmake
cmake_minimum_required(VERSION 3.16)
project(liechtenstein_passport_number LANGUAGES C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

add_library(liechtenstein_passport_number STATIC src/liechtenstein_passport_number.c)
target_include_directories(liechtenstein_passport_number PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/include)
if(NOT MSVC)
  target_compile_options(liechtenstein_passport_number PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion)
endif()

include(CTest)
if(BUILD_TESTING)
  add_executable(test_liechtenstein_passport_number tests/test_liechtenstein_passport_number.c)
  target_link_libraries(test_liechtenstein_passport_number PRIVATE liechtenstein_passport_number)
  if(NOT MSVC)
    target_compile_options(test_liechtenstein_passport_number PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion)
  endif()
  add_test(NAME test_liechtenstein_passport_number COMMAND test_liechtenstein_passport_number)
endif()
