# Rust bindings for the X-Plane SDK

This crate provides low-level Rust bindings for the [X-Plane Plugin SDK](https://developer.x-plane.com/sdk) version 4.1.1.

It includes pre-generated bindings for SDK version `XPLM410`, which corresponds to __X-Plane 12.1.0 and newer__. These bindings are created using bindgen and are intended to give Rust developers direct access to the X-Plane C API.

# Features

- Raw, unsafe Rust bindings that closely match the original C headers.
- Compatible with X-Plane 12.1.0+
- No additional abstractions - ideal for building your own higher-level wrappers.
- Bindings are generated once and stored in the repository for convenience.

# Updating the SDK to a new version

If the X-Plane SDK releases a new version and you want to regenerate bindings:

1.	Download the new SDK from the official X-Plane developer website.
2.	Place the extracted SDK contents inside the project’s `SDK/` directory, replacing or adding the new version.
3.	Remove the existing generated bindings file `src/bindings.rs`.
4.	Rebuild the crate. During the build process, bindgen will automatically generate a new bindings.rs file based on the headers inside the SDK directory.

# Notes

These bindings are intentionally low-level. You may want to build a safe abstraction layer on top of them for idiomatic Rust usage.

The generated file bindings.rs is large and machine-generated; do not edit it manually.
