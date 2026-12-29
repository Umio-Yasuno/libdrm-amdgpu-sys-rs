use crate::bindings;
use bindings::{DRM_IOCTL_BASE, DRM_COMMAND_BASE, DRM_AMDGPU_INFO, drm_amdgpu_info};
use bindings::{
    // amdgpu_gpu_info,
    drm_amdgpu_info_device,
    drm_amdgpu_info_gds,
    drm_amdgpu_info_vram_gtt,
    drm_amdgpu_memory_info,
    drm_amdgpu_info_vce_clock_table,
};
use bindings::{
    AMDGPU_INFO_NUM_BYTES_MOVED,
    AMDGPU_INFO_NUM_EVICTIONS,
    AMDGPU_INFO_VRAM_LOST_COUNTER,
    AMDGPU_INFO_DEV_INFO,
    AMDGPU_INFO_GDS_CONFIG,
    AMDGPU_INFO_VRAM_GTT,
    AMDGPU_INFO_MEMORY,
    AMDGPU_INFO_VRAM_USAGE,
    AMDGPU_INFO_VIS_VRAM_USAGE,
    AMDGPU_INFO_GTT_USAGE,
    AMDGPU_INFO_VCE_CLOCK_TABLE,
    AMDGPU_INFO_NUM_VRAM_CPU_PAGE_FAULTS,
    AMDGPU_INFO_RAS_ENABLED_FEATURES,
    AMDGPU_INFO_READ_MMR_REG,
    AMDGPU_INFO_VBIOS_INFO,
    AMDGPU_INFO_VBIOS,
    AMDGPU_INFO_VBIOS_SIZE,
    AMDGPU_INFO_HW_IP_COUNT,
    AMDGPU_INFO_HW_IP_INFO,
    AMDGPU_INFO_SENSOR,
    AMDGPU_INFO_VIDEO_CAPS,
    AMDGPU_INFO_FW_VERSION,
};
use crate::AMDGPU::{self, RasEnabledFeatures};
use AMDGPU::FW_VERSION::{FwVer, FW_TYPE};
use AMDGPU::HW_IP::{HwIpInfo, HW_IP_TYPE};
use AMDGPU::SENSOR_INFO::SENSOR_TYPE;
use AMDGPU::VBIOS::VbiosInfo;
use AMDGPU::VIDEO_CAPS::{VideoCapsInfo, CAP_TYPE};

use std::os::fd::{AsFd, AsRawFd};

use core::ptr;
use core::mem::{size_of, MaybeUninit};
use nix::{errno::Errno, ioctl_readwrite};

unsafe fn ioctl<T>(fd: impl AsFd, info_id: u32) -> Result<T, Errno> {
    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut info: MaybeUninit<T> = MaybeUninit::zeroed();

    ioctl_readwrite!(
        amdgpu_get_info_ioctl,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(info_id);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<T>() as u32);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(info.as_mut_ptr() as u64);
    }

    let r = unsafe { amdgpu_get_info_ioctl(raw_fd, arg_ptr) };

    let _ = unsafe { arg.assume_init() };
    let info = unsafe { info.assume_init() };

    r.map(|_| info)
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
/// and `dword_offset` must be a value permitted by the AMDGPU driver.
pub unsafe fn ioctl_read_mm_reg(
    fd: impl AsFd,
    dword_offset: u32,
    // count: u32,
    // instance: u32,
    // flags: u32,
) -> Result<u32, Errno> {
    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut reg: MaybeUninit<u32> = MaybeUninit::zeroed();

    ioctl_readwrite!(
        amdgpu_read_mm_reg,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(AMDGPU_INFO_READ_MMR_REG);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<u32>() as u32);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(reg.as_mut_ptr() as u64);

        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.read_mmr_reg.dword_offset).write(dword_offset);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.read_mmr_reg.count).write(1);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.read_mmr_reg.instance).write(0xFFFF_FFFF); // instance mask, full mask
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.read_mmr_reg.flags).write(0);
    }

    let r = unsafe { amdgpu_read_mm_reg(raw_fd, arg_ptr) };

    let _ = unsafe { arg.assume_init() };
    let reg = unsafe { reg.assume_init() };

    r.map(|_| reg)
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
/// and `dword_offset` must be a value permitted by the AMDGPU driver.
pub unsafe fn ioctl_read_mm_reg_vec(
    fd: impl AsFd,
    dword_offset: u32,
    count: u32,
    instance: u32,
    flags: u32,
) -> Result<Vec<u32>, Errno> {
    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut vec_reg: Vec<u32> = vec![0; count as usize];

    ioctl_readwrite!(
        amdgpu_read_mm_reg_vec,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(AMDGPU_INFO_READ_MMR_REG);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<u32>() as u32 * count);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(vec_reg.as_mut_ptr() as u64);

        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.read_mmr_reg.dword_offset).write(dword_offset);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.read_mmr_reg.count).write(count);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.read_mmr_reg.instance).write(instance);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.read_mmr_reg.flags).write(flags);
    }

    let r = unsafe { amdgpu_read_mm_reg_vec(raw_fd, arg_ptr) };
    let _ = unsafe { arg.assume_init() };

    r.map(|_| vec_reg)
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_device_info(fd: impl AsFd) -> Result<drm_amdgpu_info_device, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_DEV_INFO) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
/// Note: `usable_heap_size` equal `real_size - pin_size - reserved_size`, is not fixed.
pub unsafe fn ioctl_vram_gtt_info(fd: impl AsFd) -> Result<drm_amdgpu_info_vram_gtt, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_VRAM_GTT) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_memory_info(fd: impl AsFd) -> Result<drm_amdgpu_memory_info, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_MEMORY) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_vram_usage_info(fd: impl AsFd) -> Result<u64, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_VRAM_USAGE) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_vis_vram_usage_info(fd: impl AsFd) -> Result<u64, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_VIS_VRAM_USAGE) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_gtt_usage_info(fd: impl AsFd) -> Result<u64, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_GTT_USAGE) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_gds_info(fd: impl AsFd) -> Result<drm_amdgpu_info_gds, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_GDS_CONFIG) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
/// AMDGPU driver returns invalid [drm_amdgpu_info_vce_clock_table].
/// ref: <https://gitlab.freedesktop.org/drm/amd/-/issues/2391>
pub unsafe fn ioctl_vce_clock_info(fd: impl AsFd) -> Result<drm_amdgpu_info_vce_clock_table, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_VCE_CLOCK_TABLE) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
/// Number of VRAM page faults on CPU access
pub unsafe fn ioctl_num_vram_cpu_page_faults(fd: impl AsFd) -> Result<u64, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_NUM_VRAM_CPU_PAGE_FAULTS) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
/// Number of bytes moved for TTM migration
pub unsafe fn ioctl_num_bytes_moved(fd: impl AsFd) -> Result<u64, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_NUM_BYTES_MOVED) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
/// Number of TTM buffer evictions
pub unsafe fn ioctl_num_evictions(fd: impl AsFd) -> Result<u64, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_NUM_EVICTIONS) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_vram_lost_counter(fd: impl AsFd) -> Result<u32, Errno> {
    unsafe { ioctl(fd, AMDGPU_INFO_VRAM_LOST_COUNTER) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_ras_enabled_features(fd: impl AsFd) -> Result<RasEnabledFeatures, Errno> {
    let v = unsafe { ioctl(fd, AMDGPU_INFO_RAS_ENABLED_FEATURES)? };

    Ok(RasEnabledFeatures::new(v))
}

unsafe fn ioctl_vbios<T>(fd: impl AsFd, info_id: u32) -> Result<T, Errno> {
    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut vbios_info: MaybeUninit<T> = MaybeUninit::zeroed();

    ioctl_readwrite!(
        amdgpu_get_vbios_info_ioctl,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(AMDGPU_INFO_VBIOS);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<T>() as u32);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(vbios_info.as_mut_ptr() as u64);

        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.vbios_info.type_).write(info_id);
    }

    let r = unsafe { amdgpu_get_vbios_info_ioctl(raw_fd, arg_ptr) };

    let _ = unsafe { arg.assume_init() };
    let vbios_info = unsafe { vbios_info.assume_init() };

    r.map(|_| vbios_info)
}

unsafe fn ioctl_amdgpu_info_vbios(fd: impl AsFd) -> Result<bindings::drm_amdgpu_info_vbios, Errno> {
    unsafe { ioctl_vbios(fd, AMDGPU_INFO_VBIOS_INFO) }
}

unsafe fn ioctl_vbios_size(fd: impl AsFd) -> Result<u32, Errno> {
    unsafe { ioctl_vbios(fd, AMDGPU_INFO_VBIOS_SIZE) }
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_vbios_info(fd: impl AsFd) -> Result<VbiosInfo, Errno> {
    let vbios = unsafe { ioctl_amdgpu_info_vbios(&fd)? };
    let size = unsafe { ioctl_vbios_size(&fd)? };

    let [name, pn, ver, date] = [
        vbios.name.to_vec(),
        vbios.vbios_pn.to_vec(),
        vbios.vbios_ver_str.to_vec(),
        vbios.date.to_vec(),
    ]
    .map(|v| {
        if let Some(index) = v.iter().position(|&x| x == 0) {
            String::from_utf8(v.get(..index).unwrap_or_default().to_vec())
        } else {
            String::from_utf8(v)
        }.unwrap_or_default()
    });

    Ok(VbiosInfo { name, pn, ver, date, size })
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
/// Note: `ip_instance` must be less than `AMDGPU_HW_IP_INSTANCE_MAX_COUNT` (`0` recommended)
pub unsafe fn ioctl_hw_ip_count(
    fd: impl AsFd,
    type_: HW_IP_TYPE,
) -> Result<u32, Errno> {
    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut hw_ip_count: MaybeUninit<u32> = MaybeUninit::zeroed();

    ioctl_readwrite!(
        amdgpu_get_hw_ip_count,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(AMDGPU_INFO_HW_IP_COUNT);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.query_hw_ip.type_).write(type_ as u32);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<u32>() as u32);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(hw_ip_count.as_mut_ptr() as u64);
    }

    let r = unsafe { amdgpu_get_hw_ip_count(raw_fd, arg_ptr) };

    let _ = unsafe { arg.assume_init() };
    let hw_ip_count = unsafe { hw_ip_count.assume_init() };

    r.map(|_| hw_ip_count)
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_amdgpu_info_hw_ip(
    fd: impl AsFd,
    type_: HW_IP_TYPE,
    ip_instance: u32,
) -> Result<bindings::drm_amdgpu_info_hw_ip, Errno> {
    use bindings::drm_amdgpu_info_hw_ip;

    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut hw_ip_info: MaybeUninit<drm_amdgpu_info_hw_ip> = MaybeUninit::zeroed();

    ioctl_readwrite!(
        amdgpu_get_hw_ip_info,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(AMDGPU_INFO_HW_IP_INFO);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.query_hw_ip.type_).write(type_ as u32);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.query_hw_ip.ip_instance).write(ip_instance);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<drm_amdgpu_info_hw_ip>() as u32);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(hw_ip_info.as_mut_ptr() as u64);
    }

    let r = unsafe { amdgpu_get_hw_ip_info(raw_fd, arg_ptr) };

    let _ = unsafe { arg.assume_init() };
    let hw_ip_info = unsafe { hw_ip_info.assume_init() };

    r.map(|_| hw_ip_info)
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_hw_ip_info(fd: impl AsFd, ip_type: HW_IP_TYPE) -> Result<HwIpInfo, Errno> {
    let info = unsafe { ioctl_amdgpu_info_hw_ip(&fd, ip_type, 0)? };
    let count = unsafe { ioctl_hw_ip_count(&fd, ip_type)? };

    Ok(HwIpInfo {
        ip_type,
        info,
        count,
    })
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_sensor_info(fd: impl AsFd, sensor_type: SENSOR_TYPE) -> Result<u32, Errno> {
    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut sensor_info: MaybeUninit<u32> = MaybeUninit::zeroed();

    ioctl_readwrite!(
        amdgpu_get_sensor_info,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(AMDGPU_INFO_SENSOR);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<u32>() as u32);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(sensor_info.as_mut_ptr() as u64);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.sensor_info.type_).write(sensor_type as u32);
    }

    let r = unsafe { amdgpu_get_sensor_info(raw_fd, arg_ptr) };

    let _ = unsafe { arg.assume_init() };
    let sensor_info = unsafe { sensor_info.assume_init() };

    r.map(|_| sensor_info)
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
pub unsafe fn ioctl_video_caps_info(fd: impl AsFd, cap_type: CAP_TYPE) -> Result<VideoCapsInfo, Errno> {
    use bindings::drm_amdgpu_info_video_caps;

    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut caps_info: MaybeUninit<drm_amdgpu_info_video_caps> = MaybeUninit::zeroed();

    ioctl_readwrite!(
        amdgpu_get_video_caps_info,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(AMDGPU_INFO_VIDEO_CAPS);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<drm_amdgpu_info_video_caps>() as u32);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(caps_info.as_mut_ptr() as u64);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.video_cap.type_).write(cap_type as u32);
    }

    let r = unsafe { amdgpu_get_video_caps_info(raw_fd, arg_ptr) };

    let _ = unsafe { arg.assume_init() };
    let caps_info = unsafe { caps_info.assume_init() };

    r.map(|_| VideoCapsInfo::from((&cap_type, &caps_info)))
}

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
///
/// Note: `ip_instance` must be `0`.
pub unsafe fn ioctl_firmware_version(
    fd: impl AsFd,
    fw_type: FW_TYPE,
    ip_instance: u32,
    index: u32,
) -> Result<FwVer, Errno> {
    use bindings::drm_amdgpu_info_firmware;

    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut arg: MaybeUninit<drm_amdgpu_info> = MaybeUninit::zeroed();
    let mut fw_ver: MaybeUninit<drm_amdgpu_info_firmware> = MaybeUninit::zeroed();

    ioctl_readwrite!(
        amdgpu_get_firmware_version,
        DRM_IOCTL_BASE,
        DRM_COMMAND_BASE + DRM_AMDGPU_INFO,
        drm_amdgpu_info
    );

    let arg_ptr = arg.as_mut_ptr();

    unsafe {
        ptr::addr_of_mut!((*arg_ptr).query).write(AMDGPU_INFO_FW_VERSION);
        ptr::addr_of_mut!((*arg_ptr).return_size).write(size_of::<drm_amdgpu_info_firmware>() as u32);
        ptr::addr_of_mut!((*arg_ptr).return_pointer).write(fw_ver.as_mut_ptr() as u64);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.query_fw.fw_type).write(fw_type as u32);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.query_fw.ip_instance).write(ip_instance as u32);
        ptr::addr_of_mut!((*arg_ptr).__bindgen_anon_1.query_fw.index).write(index as u32);
    }

    let r = unsafe { amdgpu_get_firmware_version(raw_fd, arg_ptr) };

    let _ = unsafe { arg.assume_init() };
    let fw_ver = unsafe { fw_ver.assume_init() };

    let (version, feature) = (fw_ver.ver, fw_ver.feature);
    let fw_ver = FwVer {
        fw_type,
        ip_instance,
        index,
        version,
        feature,
    };

    r.map(|_| fw_ver)
}
