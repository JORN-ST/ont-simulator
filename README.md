# ont-simulator

![C++](https://img.shields.io/badge/C%2B%2B-23-blue) ![CMake](https://img.shields.io/badge/CMake-Ninja-green) ![License](https://img.shields.io/badge/License-PolyForm%20Noncommercial-red)


Single ONT simulator in C++23 based on libtrModern.

- Serial 000001-ONT-000000000001 by default.
- Sends full TR-181 model values, 3832 parameters, pseudo-true values.
- TR-069 Inform registration, response validated by libtrModern codec.
- Live telemetry: laser RSSI/Tx, temperature, uptime, FEC.
- Build: cmake -S cpp -B cpp/build && cmake --build cpp/build
- Run: ./cpp/build/ont-simulator-cpp -interval 5
