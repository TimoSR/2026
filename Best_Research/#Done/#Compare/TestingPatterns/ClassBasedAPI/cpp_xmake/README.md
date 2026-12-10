# Graphics3D (C++23 / xmake)

C++23 port of the `graphics3d` / `graphics_engine` workspace using [xmake](https://xmake.io/).

## Prerequisites

- A C++23-capable compiler (MSVC 2022/2026, Clang 17+, or GCC 13+)
- [xmake](https://xmake.io/)

Install xmake on Windows (PowerShell):

```powershell
irm https://xmake.io/psget.text | iex
```

## Build, Run, and Test

From the `cpp_xmake` directory:

```powershell
# Build the default app target (graphics3d_app)
xmake

# Run the demo app
xmake run

# Run all 22 unit tests
xmake test
```

### Build Modes

```powershell
# Debug build (default)
xmake f -m debug
xmake

# Release build
xmake f -m release
xmake
```

### Clean

```powershell
xmake clean
```

## Targets

- `graphics3d` — static library (`settings`, `engine`, `preconfig`)
- `graphics_engine` — static library (`demo`)
- `graphics3d_app` — executable entrypoint (`src/main.cpp`)
- `graphics3d_tests` — 22 unit tests (`xmake test`)
