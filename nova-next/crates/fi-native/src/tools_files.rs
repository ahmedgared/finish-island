//! File tools: zip / unzip, image convert + resize, PDF merge, disk space and temp cleanup.
//! No archive or image crate: zip goes through Windows' own tar.exe (bsdtar, in System32 since
//! Windows 10), images through WIC (the same decoder paint.rs draws with, WebP through the
//! pure-Rust decoder already in the tree), temp cleanup through boost.rs's sweep, which knows
//! what a running program still holds. Only PDF merging needs a crate: lopdf (trimmed:
//! `lopdf = { version = "0.34", default-features = false, features = ["nom_parser"] }`).
use std::{
    collections::HashSet,
    fs,
    os::windows::{fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
};

use windows::{
    core::{Interface, HSTRING},
    Win32::{
        Graphics::Imaging::*,
        System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED},
    },
};

/// CREATE_NO_WINDOW: tar.exe must not flash a console over the island.
const NO_WINDOW: u32 = 0x0800_0000;
/// FILE_ATTRIBUTE_REPARSE_POINT: a link, never followed.
const REPARSE: u32 = 0x400;

fn parent_of(file: &Path) -> &Path {
    file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))
}

fn stem_of(file: &Path) -> String {
    file.file_stem().or_else(|| file.file_name()).map(|s| s.to_string_lossy().into_owned()).filter(|s| !s.is_empty()).unwrap_or_else(|| "ملف".into())
}

/// `dir/stem.ext`, or `dir/stem (2).ext`, `(3)`… — a tool never overwrites what is already there.
fn unique_path(dir: &Path, stem: &str, ext: Option<&str>) -> PathBuf {
    let name = |n: u32| match (n, ext) {
        (1, Some(e)) => format!("{stem}.{e}"),
        (1, None) => stem.to_string(),
        (n, Some(e)) => format!("{stem} ({n}).{e}"),
        (n, None) => format!("{stem} ({n})"),
    };
    (1..).map(|n| dir.join(name(n))).find(|p| !p.exists()).unwrap()
}

/// Windows' own bsdtar, by its full path so a tar.exe planted in the working folder is never run.
fn tar_exe() -> PathBuf {
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join(r"System32\tar.exe")
}

fn run_tar(args: &[std::ffi::OsString]) -> Result<(), String> {
    let out = Command::new(tar_exe()).args(args).creation_flags(NO_WINDOW).output().map_err(|e| format!("تعذّر تشغيل أداة الأرشفة في ويندوز: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    let why = why.lines().next().unwrap_or("").trim();
    Err(if why.is_empty() { "فشلت عملية الأرشفة".into() } else { format!("فشلت عملية الأرشفة: {why}") })
}

fn absolute(file: &Path) -> PathBuf {
    std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf())
}

/// Zips files and folders (folders whole) into one archive beside the first of them: named after
/// it when there is one, «ملفات مضغوطة» when there are several, never over an existing file.
pub fn zip_files(files: &[PathBuf]) -> Result<String, String> {
    let first = files.first().ok_or("لم يتم اختيار أي ملف لضغطه")?;
    let mut names = HashSet::new();
    for f in files {
        if fs::symlink_metadata(f).is_err() {
            return Err(format!("الملف غير موجود: {}", f.display()));
        }
        // two entries with one name would silently replace each other inside the archive
        let name = f.file_name().ok_or_else(|| format!("لا يمكن ضغط هذا المسار: {}", f.display()))?.to_string_lossy().to_lowercase();
        if !names.insert(name.clone()) {
            return Err(format!("يوجد ملفان بنفس الاسم «{name}» — اضغط كل واحد على حدة أو غيّر اسم أحدهما"));
        }
    }
    let stem = if files.len() == 1 { stem_of(first) } else { "ملفات مضغوطة".into() };
    let out = unique_path(parent_of(first), &stem, Some("zip"));
    // -a picks the zip format from the extension; each file is added from its own folder by name,
    // so the archive holds the files themselves, not their whole paths. Folders must be absolute:
    // a relative -C would be read from wherever the previous -C landed.
    let mut args: Vec<std::ffi::OsString> = vec!["-a".into(), "-cf".into(), absolute(&out).into_os_string()];
    for f in files {
        let f = absolute(f);
        let mut name = f.file_name().unwrap().to_os_string();
        if name.to_string_lossy().starts_with('-') {
            name = format!("./{}", name.to_string_lossy()).into();
        }
        args.push("-C".into());
        args.push(parent_of(&f).as_os_str().to_owned());
        args.push(name);
    }
    if let Err(e) = run_tar(&args) {
        let _ = fs::remove_file(&out);
        return Err(e);
    }
    if fs::metadata(&out).map_or(true, |m| m.len() == 0) {
        let _ = fs::remove_file(&out);
        return Err("لم يتم إنشاء الأرشيف".into());
    }
    Ok(format!("تم إنشاء الأرشيف: {}", out.display()))
}

/// Extracts an archive into a new folder beside it, named after the archive. bsdtar reads zip
/// (and tar) and, without -P, keeps entries inside the folder it is given.
pub fn unzip_file(file: &Path) -> Result<String, String> {
    if !file.is_file() {
        return Err(format!("الملف غير موجود: {}", file.display()));
    }
    let dest = unique_path(parent_of(file), &stem_of(file), None);
    fs::create_dir(&dest).map_err(|e| format!("تعذّر إنشاء مجلد الفك: {e}"))?;
    let args: Vec<std::ffi::OsString> = vec!["-xf".into(), absolute(file).into_os_string(), "-C".into(), absolute(&dest).into_os_string()];
    if let Err(e) = run_tar(&args) {
        let _ = fs::remove_dir_all(&dest);
        return Err(e);
    }
    Ok(format!("تم فك الأرشيف في: {}", dest.display()))
}

/// Converts an image to png / jpg / bmp beside the original (never over it), shrinking it so its
/// longest side is at most `max_side` when that is not 0. WIC reads png/jpg/bmp/gif/tiff and,
/// where the codec pack is installed, more; WebP is decoded in Rust when Windows cannot.
pub fn convert_image(file: &Path, format: &str, max_side: u32) -> Result<String, String> {
    let (ext, container, pixel) = match format.trim().trim_start_matches('.').to_lowercase().as_str() {
        "png" => ("png", &GUID_ContainerFormatPng, &GUID_WICPixelFormat32bppBGRA),
        "jpg" | "jpeg" => ("jpg", &GUID_ContainerFormatJpeg, &GUID_WICPixelFormat24bppBGR),
        "bmp" => ("bmp", &GUID_ContainerFormatBmp, &GUID_WICPixelFormat24bppBGR),
        _ => return Err(format!("صيغة غير مدعومة: {format} — اختر png أو jpg أو bmp")),
    };
    let bytes = fs::read(file).map_err(|e| format!("تعذّرت قراءة الصورة: {e}"))?;
    let out = unique_path(parent_of(file), &stem_of(file), Some(ext));
    let made = convert(&bytes, &out, container, pixel, max_side);
    match made {
        Ok((w, h)) => Ok(format!("تم تحويل الصورة إلى {} ({w}×{h}): {}", ext.to_uppercase(), out.display())),
        Err(e) => {
            let _ = fs::remove_file(&out);
            Err(format!("تعذّر تحويل الصورة: {e}"))
        }
    }
}

fn convert(bytes: &[u8], out: &Path, container: &windows::core::GUID, pixel: &windows::core::GUID, max_side: u32) -> windows::core::Result<(u32, u32)> {
    unsafe {
        // the island already has COM on its threads; on a fresh one this starts it, and where it
        // is already started the other way round WIC, in-process, still answers
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let (source, w, h) = if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
            match webp_source(&wic, bytes) {
                Ok(s) => s,
                // the codec pack may know a WebP the Rust decoder does not (animated, say)
                Err(_) => wic_source(&wic, bytes)?,
            }
        } else {
            wic_source(&wic, bytes)?
        };
        let (nw, nh) = if max_side > 0 && w.max(h) > max_side {
            let k = max_side as f64 / w.max(h) as f64;
            (((w as f64 * k).round() as u32).max(1), ((h as f64 * k).round() as u32).max(1))
        } else {
            (w, h)
        };
        let conv = wic.CreateFormatConverter()?;
        conv.Initialize(&source, pixel, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let stream = wic.CreateStream()?;
        stream.InitializeFromFilename(&HSTRING::from(out), 0x4000_0000)?; // GENERIC_WRITE
        let enc = wic.CreateEncoder(container, std::ptr::null())?;
        enc.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        enc.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.unwrap();
        frame.Initialize(None)?;
        frame.SetSize(nw, nh)?;
        let mut format = *pixel;
        frame.SetPixelFormat(&mut format)?;
        if (nw, nh) != (w, h) {
            let scale = wic.CreateBitmapScaler()?;
            scale.Initialize(&conv, nw, nh, WICBitmapInterpolationModeFant)?;
            frame.WriteSource(&scale, std::ptr::null())?;
        } else {
            frame.WriteSource(&conv, std::ptr::null())?;
        }
        frame.Commit()?;
        enc.Commit()?;
        Ok((nw, nh))
    }
}

/// The first frame of whatever WIC can read, as a bitmap source with its size.
unsafe fn wic_source(wic: &IWICImagingFactory, bytes: &[u8]) -> windows::core::Result<(IWICBitmapSource, u32, u32)> {
    unsafe {
        let stream = wic.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let frame = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        Ok((frame.cast()?, w, h))
    }
}

/// A WebP decoded in Rust into a WIC bitmap (BGRA, alpha kept).
fn webp_source(wic: &IWICImagingFactory, bytes: &[u8]) -> windows::core::Result<(IWICBitmapSource, u32, u32)> {
    let bad = || windows::core::Error::from_hresult(windows::core::HRESULT(0x8898_2F50u32 as i32)); // WINCODEC_ERR_BADIMAGE
    let mut dec = image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(|_| bad())?;
    let (w, h) = dec.dimensions();
    let alpha = dec.has_alpha();
    let mut buf = vec![0u8; dec.output_buffer_size().ok_or_else(bad)?];
    dec.read_image(&mut buf).map_err(|_| bad())?;
    let ch = if alpha { 4 } else { 3 };
    let mut bgra = vec![0u8; (w * h * 4) as usize];
    for (i, px) in bgra.chunks_exact_mut(4).enumerate() {
        let s = &buf[i * ch..i * ch + ch];
        px[0] = s[2];
        px[1] = s[1];
        px[2] = s[0];
        px[3] = if alpha { s[3] } else { 255 };
    }
    let bmp = unsafe { wic.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat32bppBGRA, w * 4, &bgra)? };
    Ok((bmp.cast()?, w, h))
}

/// Merges PDFs, in the order given, into «name (مدمج).pdf» beside the first. Pages keep their
/// size, rotation and resources (inherited ones are copied onto the page); outlines and the
/// documents' metadata do not carry over. A password-protected file is refused, not half-read.
pub fn merge_pdfs(files: &[PathBuf]) -> Result<String, String> {
    use lopdf::{Dictionary, Document, Object, ObjectId};
    if files.len() < 2 {
        return Err("اختر ملفين PDF على الأقل للدمج".into());
    }
    let mut merged = Document::with_version("1.5");
    let mut page_ids: Vec<ObjectId> = Vec::new();
    let mut page_dicts: Vec<(ObjectId, Dictionary)> = Vec::new();
    let mut next_id = 1;
    for file in files {
        let mut doc = Document::load(file).map_err(|e| format!("تعذّرت قراءة «{}»: {e}", file.display()))?;
        if doc.trailer.get(b"Encrypt").is_ok() {
            return Err(format!("الملف محمي بكلمة مرور ولا يمكن دمجه: {}", file.display()));
        }
        doc.renumber_objects_with(next_id);
        next_id = doc.max_id + 1;
        // get_pages is keyed by page number, so this is reading order, not object order
        let pages: Vec<ObjectId> = doc.get_pages().into_values().collect();
        if pages.is_empty() {
            return Err(format!("لا توجد صفحات في: {}", file.display()));
        }
        for id in &pages {
            let mut dict = doc.objects.get(id).and_then(|o| o.as_dict().ok()).cloned().ok_or_else(|| format!("صفحة تالفة في: {}", file.display()))?;
            // MediaBox / Resources / CropBox / Rotate may live on a parent Pages node, which is
            // not carried over: copy down whatever the page itself does not say
            let mut parent = match dict.get(b"Parent") {
                Ok(Object::Reference(p)) => Some(*p),
                _ => None,
            };
            while let Some(p) = parent {
                let Some(node) = doc.objects.get(&p).and_then(|o| o.as_dict().ok()) else { break };
                for key in [&b"Resources"[..], b"MediaBox", b"CropBox", b"Rotate"] {
                    if !dict.has(key) {
                        if let Ok(v) = node.get(key) {
                            dict.set(key, v.clone());
                        }
                    }
                }
                parent = match node.get(b"Parent") {
                    Ok(Object::Reference(p)) => Some(*p),
                    _ => None,
                };
            }
            page_ids.push(*id);
            page_dicts.push((*id, dict));
        }
        for (id, object) in doc.objects {
            // the old catalog and page tree are rebuilt below; outlines point at pages of one
            // document only and would lie in the merged one
            if !matches!(object.type_name().unwrap_or(""), "Catalog" | "Pages" | "Page" | "Outlines" | "Outline") {
                merged.objects.insert(id, object);
            }
        }
    }
    merged.max_id = next_id - 1;
    let mut pages = Dictionary::new();
    pages.set("Type", Object::Name(b"Pages".to_vec()));
    pages.set("Kids", page_ids.iter().map(|id| Object::Reference(*id)).collect::<Vec<_>>());
    pages.set("Count", page_ids.len() as i64);
    let pages_id = merged.add_object(pages);
    for (id, mut dict) in page_dicts {
        dict.set("Parent", Object::Reference(pages_id));
        merged.objects.insert(id, Object::Dictionary(dict));
    }
    let mut catalog = Dictionary::new();
    catalog.set("Type", Object::Name(b"Catalog".to_vec()));
    catalog.set("Pages", Object::Reference(pages_id));
    let catalog_id = merged.add_object(catalog);
    merged.trailer.set("Root", catalog_id);
    merged.prune_objects();
    let out = unique_path(parent_of(&files[0]), &format!("{} (مدمج)", stem_of(&files[0])), Some("pdf"));
    let total = page_ids.len();
    if let Err(e) = merged.save(&out) {
        let _ = fs::remove_file(&out);
        return Err(format!("تعذّر حفظ الملف المدمج: {e}"));
    }
    // read it back: a merge that lost pages must say so, not hand over a short file
    match Document::load(&out) {
        Ok(back) if back.get_pages().len() == total => Ok(format!("تم دمج {total} صفحة في: {}", out.display())),
        _ => {
            let _ = fs::remove_file(&out);
            Err("فشل الدمج: الملف الناتج لا يحتوي كل الصفحات".into())
        }
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetDiskFreeSpaceExW(dir: *const u16, free_for_me: *mut u64, total: *mut u64, free: *mut u64) -> i32;
}

/// (free, total) gigabytes of the system drive, as Windows counts them (1024³). Declared here
/// rather than through the windows crate, whose Storage_FileSystem feature the app does not carry.
pub fn disk_free_gb() -> Option<(f64, f64)> {
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let root: Vec<u16> = format!("{drive}\\").encode_utf16().chain([0]).collect();
    let (mut free, mut total) = (0u64, 0u64);
    let ok = unsafe { GetDiskFreeSpaceExW(root.as_ptr(), &mut free, &mut total, std::ptr::null_mut()) };
    (ok != 0 && total > 0).then(|| (free as f64 / (1u64 << 30) as f64, total as f64 / (1u64 << 30) as f64))
}

fn dir_bytes(dir: &Path, depth: u32) -> u64 {
    if depth > 64 {
        return 0;
    }
    let Ok(list) = fs::read_dir(dir) else { return 0 };
    list.flatten()
        .map(|e| match fs::symlink_metadata(e.path()) {
            Ok(m) if m.file_attributes() & REPARSE != 0 => 0,
            Ok(m) if m.is_dir() => dir_bytes(&e.path(), depth + 1),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// How much the user's temp folder holds, megabytes.
pub fn temp_size_mb() -> f64 {
    crate::boost::temp_folder().map_or(0.0, |d| dir_bytes(&d, 0) as f64 / (1u64 << 20) as f64)
}

/// Deletes temp files older than a day and says how much came back. boost.rs's sweep does the
/// deleting: links are not followed, and a folder a running program holds open stays whole.
pub fn clean_temp() -> Result<String, String> {
    let dir = crate::boost::temp_folder().ok_or("تعذّر الوصول إلى مجلد الملفات المؤقتة")?;
    let freed = crate::boost::sweep(&dir) as f64 / (1u64 << 20) as f64;
    Ok(if freed < 0.05 {
        "لا توجد ملفات مؤقتة قديمة لحذفها".into()
    } else {
        format!("تم حذف {freed:.1} ميجابايت من الملفات المؤقتة القديمة")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_never_collide() {
        let dir = std::env::temp_dir().join(format!("fi-tools-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(unique_path(&dir, "a", Some("zip")), dir.join("a.zip"));
        fs::write(dir.join("a.zip"), "x").unwrap();
        assert_eq!(unique_path(&dir, "a", Some("zip")), dir.join("a (2).zip"));
        fs::create_dir(dir.join("a")).unwrap();
        assert_eq!(unique_path(&dir, "a", None), dir.join("a (2)"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_system_drive_has_room_counted() {
        let (free, total) = disk_free_gb().expect("system drive");
        assert!(total > 1.0 && (0.0..=total).contains(&free));
    }
}
