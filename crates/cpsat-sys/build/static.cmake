# CMake runs this before every project() call. The dependency script of
# OR-Tools sets the first two to ON, and bzip2 builds a DLL by default.
set(BUILD_SHARED_LIBS OFF)
set(protobuf_BUILD_SHARED_LIBS OFF)
set(ENABLE_SHARED_LIB OFF)
set(ENABLE_STATIC_LIB ON)
