use std::io;
use std::path::Path;

use imagesize::ImageError;

use crate::util::dimensions::DimensionsExtractor;
use crate::util::Dimensions;

pub struct ImageDimensionsExtractor;

impl ImageDimensionsExtractor {
    const EXTENSIONS: [&'static str; 15] = [
        "bmp", "exr", "gif", "heic", "heif", "jpeg", "jpg", "jxl", "png", "psb", "psd", "tga", "tif",
        "tiff", "webp",
    ];
}

impl DimensionsExtractor for ImageDimensionsExtractor {
    fn supports_ext(&self, ext_lowercase: &str) -> bool {
        ImageDimensionsExtractor::EXTENSIONS.contains(&ext_lowercase)
    }

    fn try_read_dimensions(&self, path: &Path) -> io::Result<Option<Dimensions>> {
        let dimensions = imagesize::size(path).map_err(|err| match err {
            ImageError::NotSupported => {
                io::Error::new(io::ErrorKind::InvalidInput, ImageError::NotSupported)
            }
            ImageError::CorruptedImage => {
                io::Error::new(io::ErrorKind::InvalidData, ImageError::CorruptedImage)
            }
            ImageError::IoError(e) => e,
        })?;
        Ok(Some(Dimensions {
            width: dimensions.width,
            height: dimensions.height,
        }))
    }
}

#[cfg(test)]
mod test {
    use super::ImageDimensionsExtractor;
    use crate::util::dimensions::{test::test_successful, Dimensions};
    use std::error::Error;

    fn do_test_success(ext: &str, w: usize, h: usize) -> Result<(), Box<dyn Error>> {
        let res_path = String::from("image/rust-logo-blk.") + ext;
        test_successful(
            ImageDimensionsExtractor,
            &res_path,
            Some(Dimensions {
                width: w,
                height: h,
            }),
        )
    }

    #[test]
    pub fn test_bmp() -> Result<(), Box<dyn Error>> {
        do_test_success("bmp", 144, 144)
    }

    #[test]
    pub fn test_gif() -> Result<(), Box<dyn Error>> {
        do_test_success("gif", 144, 144)
    }

    #[test]
    pub fn test_jpeg() -> Result<(), Box<dyn Error>> {
        do_test_success("jpeg", 144, 144)
    }

    #[test]
    pub fn test_jpg() -> Result<(), Box<dyn Error>> {
        do_test_success("jpg", 144, 144)
    }

    #[test]
    pub fn test_png() -> Result<(), Box<dyn Error>> {
        do_test_success("png", 144, 144)
    }

    #[test]
    pub fn test_tiff() -> Result<(), Box<dyn Error>> {
        do_test_success("tiff", 144, 144)
    }

    #[test]
    pub fn test_webp() -> Result<(), Box<dyn Error>> {
        do_test_success("webp", 144, 144)
    }

    fn read_temp(name: &str, bytes: &[u8]) -> Option<Dimensions> {
        let tmp = std::env::temp_dir().join(name);
        std::fs::write(&tmp, bytes).unwrap();
        let result = crate::util::dimensions::get_dimensions(&tmp);
        let _ = std::fs::remove_file(&tmp);
        result
    }

    #[test]
    fn short_tiff_extension_is_read_like_the_long_one() {
        let path = std::env::var("CARGO_MANIFEST_DIR").unwrap() + "/resources/test/image/rust-logo-blk.tiff";
        let bytes = std::fs::read(path).unwrap();
        let expected = Some(Dimensions { width: 144, height: 144 });
        assert_eq!(read_temp("fselect_test_short_ext.tif", &bytes), expected);
        assert_eq!(read_temp("fselect_test_short_ext_upper.TIF", &bytes), expected);
    }

    #[test]
    fn exr_dimensions_come_from_the_data_window() {
        fn attribute(name: &str, kind: &str, value: &[u8]) -> Vec<u8> {
            let mut bytes = Vec::new();
            bytes.extend_from_slice(name.as_bytes());
            bytes.push(0);
            bytes.extend_from_slice(kind.as_bytes());
            bytes.push(0);
            bytes.extend_from_slice(&(value.len() as u32).to_le_bytes());
            bytes.extend_from_slice(value);
            bytes
        }
        let window: Vec<u8> = [0i32, 0, 2, 1].iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut exr = vec![0x76, 0x2f, 0x31, 0x01, 2, 0, 0, 0];
        exr.extend(attribute("compression", "compression", &[0]));
        exr.extend(attribute("dataWindow", "box2i", &window));
        exr.extend(attribute("displayWindow", "box2i", &window));
        exr.push(0);
        assert_eq!(
            read_temp("fselect_test_dimensions.exr", &exr),
            Some(Dimensions { width: 3, height: 2 })
        );
    }
}
