//! Port of `system/language/english/imglib_lang.php`.

pub fn lines() -> &'static [(&'static str, &'static str)] {
    &[
        (
            "imglib_source_image_required",
            "You must specify a source image in your preferences.",
        ),
        (
            "imglib_gd_required",
            "The GD image library is required for this feature.",
        ),
        (
            "imglib_unsupported_imagecreate",
            "Your server does not support the GD function required to process this type of image.",
        ),
        (
            "imglib_gif_not_supported",
            "GIF images are often not supported due to licensing restrictions. You may have to use JPG or PNG images instead.",
        ),
        ("imglib_jpg_not_supported", "JPG images are not supported."),
        ("imglib_png_not_supported", "PNG images are not supported."),
        (
            "imglib_save_failed",
            "Unable to save the image. Please make sure the image and file directory are writable.",
        ),
    ]
}
