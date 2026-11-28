cmake_minimum_required(VERSION 3.22.1)
project(llama_android LANGUAGES C CXX)

if(NOT DEFINED LLAMA_CPP_DIR)
    message(FATAL_ERROR "Pass -DLLAMA_CPP_DIR=/path/to/llama.cpp")
endif()

add_subdirectory(${LLAMA_CPP_DIR} ${CMAKE_BINARY_DIR}/llama_build EXCLUDE_FROM_ALL)

add_library(llama_android SHARED llama_jni.cpp)
target_include_directories(llama_android PRIVATE ${LLAMA_CPP_DIR}/include ${LLAMA_CPP_DIR}/ggml/include)
target_link_options(llama_android PRIVATE "-Wl,-z,max-page-size=16384")
target_link_libraries(llama_android PRIVATE llama log android)
