# Rust bindings for the X-Plane SDK

This crate provides low-level Rust bindings for the [X-Plane Plugin SDK](https://developer.x-plane.com/sdk) version **4.3.0**.

It includes pre-generated bindings for SDK version `XPLM430`, which corresponds to __X-Plane 12.4.0 and newer__. These bindings are created using bindgen and are intended to give Rust developers direct access to the X-Plane C API.

# Features

- Raw, unsafe Rust bindings that closely match the original C headers.
- Compatible with X-Plane 12.4.0+
- XPLMInitFlight / XPLMUpdateFlight APIs for full control over flight creation and editing
- Third MDC (Multi-Function Display Unit) exposed in the avionics API
- No additional abstractions — ideal for building your own higher-level wrappers.
- Bindings are generated once and stored in the repository for convenience.

# Updating the SDK to a new version

If the X-Plane SDK releases a new version and you want to regenerate bindings:

1. Download the new SDK from the official X-Plane developer website.
   - Official downloads: <https://developer.x-plane.com/sdk/plugin-sdk-downloads>
2. Place the extracted SDK contents inside the project's `SDK/` directory, replacing or adding the new version.
3. Remove the existing generated bindings file `src/bindings.rs`.
4. Rebuild the crate. During the build process, bindgen will automatically generate a new `bindings.rs` file based on the headers inside the SDK directory.
5. Update the `-DXPLM...` flags in `build.rs` to match the new SDK version.

# Notes

These bindings are intentionally low-level. You may want to build a safe abstraction layer on top of them for idiomatic Rust usage.

The generated file `bindings.rs` is large and machine-generated; do not edit it manually.

## SDK Changelog

### 4.3.0 (2026-02-21)

- New `XPLMInitFlight` / `XPLMUpdateFlight` APIs in `XPLMPlanes` for complete control over flight creation and editing
- Third MDCU exposed in the avionics API
- Requires X-Plane 12.4.0 or newer

### 4.2.0 (2025-10-31)

- New weather APIs for multi-point custom weather
- Extended texture ID enumerations for radar return texture access
- Double-precision instance location and scenery coordinate shift support
- Extended cursor enumerations for display and avionic cursor callbacks
- Requires X-Plane 12.3.0 or newer

### 4.1.1 (2024-10-10)

- Bug fix: dylib link paths on included XPLM and XPWidgets frameworks updated for compatibility

### 4.1.0 (2024-04-10)

- New `XPLMAvionics` APIs for custom plugin-driven glass displays
- New `XPLMNavigation` APIs for FMS and flight-plan interaction
- Requires X-Plane 12.1.0 or newer
