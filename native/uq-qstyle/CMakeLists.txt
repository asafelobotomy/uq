# uQ's Qt Widgets style plugin: cmake -S native/uq-qstyle -B build && cmake --build build
# Tests: add -DUQ_QSTYLE_TESTS=ON, then ctest --test-dir build. Installs to Qt's styles/ folder.
cmake_minimum_required(VERSION 3.21)
project(uqstyle LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 REQUIRED COMPONENTS Core Gui Widgets)

set(UQ_THEME_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../uq-theme)
add_library(uqstyle_core STATIC uqstyle.cpp uqstyle_draw.cpp uqstyle_controls.cpp uqstyle.h
            ${UQ_THEME_DIR}/uqtheme.cpp ${UQ_THEME_DIR}/uqtheme.h)
set_target_properties(uqstyle_core PROPERTIES POSITION_INDEPENDENT_CODE ON)
target_include_directories(uqstyle_core PUBLIC ${CMAKE_CURRENT_SOURCE_DIR} ${UQ_THEME_DIR})
target_link_libraries(uqstyle_core PUBLIC Qt6::Core Qt6::Gui Qt6::Widgets)

add_library(uqstyle MODULE plugin.cpp)
target_link_libraries(uqstyle PRIVATE uqstyle_core)
set_target_properties(uqstyle PROPERTIES LIBRARY_OUTPUT_DIRECTORY ${CMAKE_BINARY_DIR}/plugins/styles)

install(TARGETS uqstyle LIBRARY DESTINATION ${QT6_INSTALL_PREFIX}/${QT6_INSTALL_PLUGINS}/styles)

option(UQ_QSTYLE_TESTS "Build the uq-qstyle tests" OFF)
if(UQ_QSTYLE_TESTS)
    find_package(Qt6 REQUIRED COMPONENTS Test)
    enable_testing()
    foreach(t tst_uqstyle tst_uqstyle_render)
        add_executable(${t} test/${t}.cpp test/fixture.h)
        target_link_libraries(${t} PRIVATE uqstyle_core Qt6::Test)
        target_compile_definitions(${t} PRIVATE
            UQ_GOLDEN_DIR="${CMAKE_CURRENT_SOURCE_DIR}/../../crates/uq-core/tests/golden"
            UQ_PLUGIN_DIR="${CMAKE_BINARY_DIR}/plugins")
        add_dependencies(${t} uqstyle)
        add_test(NAME ${t} COMMAND ${t})
        set_tests_properties(${t} PROPERTIES ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QT_QPA_PLATFORMTHEME=;QT_STYLE_OVERRIDE=")
    endforeach()
endif()
