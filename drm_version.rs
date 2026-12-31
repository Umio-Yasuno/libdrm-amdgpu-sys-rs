#[cfg(any(feature = "link_drm", feature = "ioctl"))]
use crate::bindings;

use crate::AMDGPU::DeviceHandle;
use core::ffi::CStr;
#[cfg(any(feature = "link_drm", feature = "ioctl"))]
use std::os::fd::{AsFd, AsRawFd};

#[derive(Debug, Clone)]
pub struct drmVersion {
    pub version_major: i32,
    pub version_minor: i32,
    pub version_patchlevel: i32,
    pub name: String,
    pub date: String,
    pub desc: String,
}

impl DeviceHandle {
    #[cfg(any(feature = "link_drm", feature = "dynamic_loading"))]
    pub fn get_drm_version_struct(&self) -> Result<drmVersion, i32> {
        #[cfg(feature = "link_drm")]
        let (get_func, free_func) = (bindings::drmGetVersion, bindings::drmFreeVersion);
        #[cfg(feature = "dynamic_loading")]
        let (get_func, free_func) = (self.libdrm.drmGetVersion, self.libdrm.drmFreeVersion);

        let drm_ver_ptr = unsafe { get_func(self.fd) };

        if drm_ver_ptr.is_null() {
            return Err(-libc::EFAULT);
        }

        let ver = unsafe { core::ptr::read(drm_ver_ptr) };

        let [name, date, desc] = [ver.name, ver.date, ver.desc].map(|v| {
            if v.is_null() {
                String::new()
            } else {
                unsafe {
                    CStr::from_ptr(v)
                        .to_str()
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                }
            }
        });

        unsafe { free_func(drm_ver_ptr) }

        Ok(drmVersion {
            version_major: ver.version_major,
            version_minor: ver.version_minor,
            version_patchlevel: ver.version_patchlevel,
            name,
            date,
            desc,
        })
    }
}

#[cfg(feature = "link_drm")]
pub fn get_drm_version_struct_with_fd(fd: impl AsFd) -> Result<drmVersion, i32> {
    #[cfg(feature = "link_drm")]
    let (get_func, free_func) = (bindings::drmGetVersion, bindings::drmFreeVersion);

    let fd = fd.as_fd();
    let drm_ver_ptr = unsafe { get_func(fd.as_raw_fd()) };

    if drm_ver_ptr.is_null() {
        return Err(-libc::EFAULT);
    }

    let ver = unsafe { core::ptr::read(drm_ver_ptr) };

    let [name, date, desc] = [ver.name, ver.date, ver.desc].map(|v| {
        if v.is_null() {
            String::new()
        } else {
            unsafe {
                CStr::from_ptr(v)
                    .to_str()
                    .map(|s| s.to_string())
                    .unwrap_or_default()
            }
        }
    });

    unsafe { free_func(drm_ver_ptr) }

    Ok(drmVersion {
        version_major: ver.version_major,
        version_minor: ver.version_minor,
        version_patchlevel: ver.version_patchlevel,
        name,
        date,
        desc,
    })
}

#[cfg(feature = "ioctl")]
use nix::{errno::Errno, ioctl_readwrite};

/// # Safety
///
/// `fd` must be a file descriptor that has opened a valid AMDGPU device,
#[cfg(feature = "ioctl")]
pub unsafe fn ioctl_drm_version_struct(fd: impl AsFd) -> Result<drmVersion, Errno> {
    use core::ffi::c_char;
    use core::mem::MaybeUninit;

    const DRM_IOCTL_VERSION: u32 = 0x0;

    let fd = fd.as_fd();
    let raw_fd = fd.as_raw_fd();

    let mut drm_ver: MaybeUninit<bindings::drm_version> = MaybeUninit::zeroed();
    let drm_ver_ptr = drm_ver.as_mut_ptr();

    ioctl_readwrite!(
        drm_get_version,
        bindings::DRM_IOCTL_BASE,
        DRM_IOCTL_VERSION,
        bindings::drm_version
    );

    if let Err(e) = unsafe { drm_get_version(raw_fd, drm_ver_ptr) } {
        let _ = unsafe { drm_ver.assume_init() };
        return Err(e);
    }

    let name_len = unsafe { (*drm_ver_ptr).name_len as usize + 1 };
    let date_len = unsafe { (*drm_ver_ptr).date_len as usize + 1 };
    let desc_len = unsafe { (*drm_ver_ptr).desc_len as usize + 1 };

    let mut name: Vec<c_char> = vec![0; name_len];
    let mut date: Vec<c_char> = vec![0; date_len];
    let mut desc: Vec<c_char> = vec![0; desc_len];

    let name_ptr = name.as_mut_ptr();
    let date_ptr = date.as_mut_ptr();
    let desc_ptr = desc.as_mut_ptr();

    unsafe {
        (&raw mut (*drm_ver_ptr).name).write(name_ptr);
        (&raw mut (*drm_ver_ptr).date).write(date_ptr);
        (&raw mut (*drm_ver_ptr).desc).write(desc_ptr);
    }

    let r = unsafe { drm_get_version(raw_fd, drm_ver_ptr) };
    let drm_ver = unsafe { drm_ver.assume_init() };

    name[name_len - 1] = '\0' as c_char;
    date[date_len - 1] = '\0' as c_char;
    desc[desc_len - 1] = '\0' as c_char;

    let name = unsafe { CStr::from_ptr(name_ptr).to_string_lossy().to_string() };
    let date = unsafe { CStr::from_ptr(date_ptr).to_string_lossy().to_string() };
    let desc = unsafe { CStr::from_ptr(desc_ptr).to_string_lossy().to_string() };

    r.map(|_| drmVersion {
        version_major: drm_ver.version_major,
        version_minor: drm_ver.version_minor,
        version_patchlevel: drm_ver.version_patchlevel,
        name,
        date,
        desc,
    })
}
