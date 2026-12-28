# Desktop Monitor

A hover-to-expand system monitor widget for Ubuntu, written in Rust with egui.

## Features
- CPU, RAM and battery gauges
- Live graphs
- Storage and network details
- Connected devices with battery levels
- Process search and termination

## Run

    cargo run --release

## Build a .deb

    cargo deb

It runs through XWayland so it can stay on top on GNOME.
Built with help from Claude.
