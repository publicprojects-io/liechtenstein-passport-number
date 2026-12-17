cmake_minimum_required(VERSION 3.16)

project(liechtenstein_passport_number
  VERSION 0.1.1
  DESCRIPTION "Validate the National Passport Number of Liechtenstein"
  HOMEPAGE_URL "https://github.com/publicprojects-io/liechtenstein-passport-number/tree/main/implementations/cpp"
  LANGUAGES CXX)

include(GNUInstallDirs)

# The header-only library: link publicprojects::liechtenstein_passport_number to get the include path and C++17.
add_library(liechtenstein_passport_number INTERFACE)
add_library(publicprojects::liechtenstein_passport_number ALIAS liechtenstein_passport_number)
target_include_directories(liechtenstein_passport_number INTERFACE
  $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
  $<INSTALL_INTERFACE:${CMAKE_INSTALL_INCLUDEDIR}>)
target_compile_features(liechtenstein_passport_number INTERFACE cxx_std_17)

# cmake --install puts the header and a package configuration in place, so that
# find_package(liechtenstein_passport_number CONFIG REQUIRED) provides publicprojects::liechtenstein_passport_number.
install(TARGETS liechtenstein_passport_number EXPORT liechtenstein_passport_number-targets)
install(DIRECTORY include/ DESTINATION ${CMAKE_INSTALL_INCLUDEDIR})
install(EXPORT liechtenstein_passport_number-targets
  FILE liechtenstein_passport_numberConfig.cmake
  NAMESPACE publicprojects::
  DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/liechtenstein_passport_number)

# The tests build only when this is the top-level project, not when it is fetched by another.
if(CMAKE_SOURCE_DIR STREQUAL CMAKE_CURRENT_SOURCE_DIR)
  option(BUILD_TESTING "Build the tests" ON)
  if(BUILD_TESTING)
    enable_testing()
    add_executable(test_liechtenstein_passport_number tests/test_liechtenstein_passport_number.cpp tests/second_unit.cpp)
    target_link_libraries(test_liechtenstein_passport_number PRIVATE publicprojects::liechtenstein_passport_number)
    set_target_properties(test_liechtenstein_passport_number PROPERTIES CXX_EXTENSIONS OFF)
    if(MSVC)
      target_compile_options(test_liechtenstein_passport_number PRIVATE /W4 /WX /utf-8)
    else()
      target_compile_options(test_liechtenstein_passport_number PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow)
    endif()
    add_test(NAME test_liechtenstein_passport_number COMMAND test_liechtenstein_passport_number)
  endif()
endif()
