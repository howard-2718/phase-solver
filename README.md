# Ultrasonic Levitation - Updated Rust Phase Solver
Companion project to the [ultrasonic-levitation](https://github.com/howard-2718/ultrasonic-levitation) capstone project. Given an input list of (t,x,y,z) points in space-time, it solves for the phase offsets required for a grid of transducers to produce corresponding "traps" in a pressure field. It is meant for use specifically with our hardware (custom-built PCBs).

To run this project:
1. Execute "cargo run" in the main directory. Errors may appear if the hardware is not properly configured and connected to the device running this project.
