# Changelog

## [Unreleased]

## [0.10.0] - 2026-12-31

19 commits since `v0.9.0` (2026-08-26 to 2026-12-31), including the
version bump in `65f7462`.

### Added

- **`ioctl` feature** (new, opt-in): access AMDGPU device information
  directly via `ioctl(2)`, without linking `libdrm`/`libdrm_amdgpu`.
  - Enables the optional `nix` dependency (feature `ioctl`, `nix` 0.32,
    `ioctl` feature only).
  - New module `AMDGPU::ioctl`, re-exported from `AMDGPU` when the
    feature is enabled.
  - New functions: `ioctl_read_mm_reg`, `ioctl_read_mm_reg_vec`,
    `ioctl_device_info`, `ioctl_vram_gtt_info`, `ioctl_memory_info`,
    `ioctl_vram_usage_info`, `ioctl_vis_vram_usage_info`,
    `ioctl_gtt_usage_info`, `ioctl_gds_info`, `ioctl_vce_clock_info`,
    `ioctl_num_vram_cpu_page_faults`, `ioctl_num_bytes_moved`,
    `ioctl_num_evictions`, `ioctl_vram_lost_counter`,
    `ioctl_ras_enabled_features`, `ioctl_vbios_info`,
    `ioctl_hw_ip_count`, `ioctl_amdgpu_info_hw_ip`, `ioctl_hw_ip_info`,
    `ioctl_sensor_info`, `ioctl_video_caps_info`, `ioctl_firmware_version`,
    and `ioctl_drm_version_struct` (in `drm_version.rs`).
  - New example `examples/ioctl.rs` (`cargo run --example ioctl --features ioctl`).
  - README documents the new `ioctl` feature flag.
- **GC_11_5_4 / GFX11.7 support** (`b087267`, `c03a188`):
  - New `CHIP_GFX1170` and `CHIP_GFX1171` `ASIC_NAME` variants, plus
    `CHIP_GFX1156` (`GC_11_5_0` revision `0xD0..0xFF`).
  - New `CHIP_CLASS::GFX11_7` variant (and `ASIC_NAME` -> `CHIP_CLASS`
    mapping for `GFX1170`/`GFX1171`).
  - `GC_11_5_4` family comment updated to note "Medusa".
- **`GPU_INFO::enabled_rb_pipes()`**: returns the number of enabled
  render-backend pipes (from `enabled_rb_pipes_mask` / `enabled_rb_pipes_mask_hi`),
  for both `amdgpu_gpu_info` and `drm_amdgpu_info_device`.
- CI: `cargo check --no-default-features --features="ioctl"` added to
  `.github/workflows/check.yml`.

### Changed

- **`GPU_INFO::calc_rop_count()` now uses enabled RB pipes** (PR #15,
  `c391277`): `enabled_rb_pipes() * rop_per_rb()` instead of
  `rb_pipes() * rop_per_rb()`. Counts only active render-backend pipes,
  so values can be lower than before on GPUs with disabled pipes.
- **`build.rs` (bindgen)**: `DRM_IOCTL_*` / `DRM_COMMAND_*` constants and
  the `drm_version` / `drm_version_t` / `drm_list` / `drm_list_t` types
  are now blocklisted in the bindgen config, so they are no longer generated
  for `bindings/dyn_drm_amdgpu.rs` on regeneration. The ioctl feature now
  defines its own `DRM_IOCTL_BASE` / ioctl numbers instead of relying on the
  generated bindings. Note: the currently committed `bindings/drm.rs` and
  `bindings/dyn_drm.rs` still contain those constants/types; they were
  regenerated in `1e09f67` before the blocklist was added, and will be
  dropped on the next `cargo build --features=buildtime_bindgen`.
- **Code formatting**: whole-tree `rustfmt` pass (`76ed28a`, "fmt").
  No behavioural changes, but diffs are large (51 files, mostly whitespace).

### Fixed

- `ioctl_sensor_info` and `ioctl_video_caps_info` corrections
  (`fbd1dfa`, `8f7b81e`).
- `ioctl_drm_version_struct` for aarch64 / riscv64 (`aaea9d3`); uses
  `&raw mut` pointer access (`cac8580`).
- `drm_version` handling when the `ioctl` feature is enabled
  (`2f11333`).

