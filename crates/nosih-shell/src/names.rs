//! Human-readable names for apps or shell items, used in dock labels.

use std::{ffi::c_void, path::Path};

use windows::{
    Win32::{
        Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW},
        System::Com::CoTaskMemFree,
        UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY},
    },
    core::{HSTRING, w},
};

/// Display name: the executable description (for example, "Visual Studio Code"),
/// otherwise the shell name (for example, "Recycle Bin"), or finally the file
/// name without its extension.
///
/// Requires COM to be initialized on the calling thread.
#[must_use]
pub fn display_name(parsing_name: &str) -> String {
    file_description(parsing_name)
        .or_else(|| shell_name(parsing_name))
        .map(|name| name.trim().trim_end_matches(".exe").to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| {
            Path::new(parsing_name).file_stem().map_or_else(
                || parsing_name.to_owned(),
                |stem| stem.to_string_lossy().into_owned(),
            )
        })
}

unsafe fn read_u16s_in_bounds(
    value: *const c_void,
    count: usize,
    data_start: usize,
    data_end: usize,
) -> Option<Vec<u16>> {
    let byte_len = count.checked_mul(size_of::<u16>())?;
    let ptr = value as usize;
    if ptr < data_start || ptr.checked_add(byte_len)? > data_end {
        return None;
    }
    let bytes = value.cast::<u8>();
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        // SAFETY: `ptr + count * 2 <= data_end`, and `read_unaligned` handles arbitrary alignment.
        let unit = unsafe { bytes.add(i * size_of::<u16>()).cast::<u16>().read_unaligned() };
        out.push(unit);
    }
    Some(out)
}

fn file_description(path: &str) -> Option<String> {
    let path = HSTRING::from(path);
    // SAFETY: The 4-byte-aligned buffer has at least `size` bytes, and pointers
    // returned by VerQueryValueW are bounds-checked against it while it remains alive.
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u32; (size as usize).div_ceil(4)];
        GetFileVersionInfoW(&path, None, size, data.as_mut_ptr().cast()).ok()?;

        let data_start = data.as_ptr() as usize;
        let data_end = data_start.checked_add(data.len().checked_mul(size_of::<u32>())?)?;

        let mut value: *mut c_void = std::ptr::null_mut();
        let mut len = 0u32;
        let found = VerQueryValueW(
            data.as_ptr().cast(),
            w!("\\VarFileInfo\\Translation"),
            &mut value,
            &mut len,
        );
        if !found.as_bool() || value.is_null() || len < 4 {
            return None;
        }
        // Each translation is a pair of 16-bit language and code-page values.
        let pair = read_u16s_in_bounds(value, 2, data_start, data_end)?;
        let key = HSTRING::from(format!(
            "\\StringFileInfo\\{:04x}{:04x}\\FileDescription",
            pair[0], pair[1]
        ));

        value = std::ptr::null_mut();
        len = 0;
        let found = VerQueryValueW(data.as_ptr().cast(), &key, &mut value, &mut len);
        if !found.as_bool() || value.is_null() || len == 0 {
            return None;
        }
        let wide = read_u16s_in_bounds(value, len as usize, data_start, data_end)?;
        let end = wide.iter().position(|&unit| unit == 0).unwrap_or(wide.len());
        Some(String::from_utf16_lossy(&wide[..end]))
    }
}

fn shell_name(parsing_name: &str) -> Option<String> {
    // SAFETY: The shell-returned string is copied and then freed with
    // the allocator that created it.
    unsafe {
        let item: IShellItem =
            SHCreateItemFromParsingName(&HSTRING::from(parsing_name), None).ok()?;
        let raw = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let name = raw.to_string().ok();
        CoTaskMemFree(Some(raw.as_ptr().cast()));
        name
    }
}
