//! Module for downloading and processing web application icons.
//!
//! This module implements a multi-strategy approach to find the best possible
//! icon for a given URL, including Wikimedia Commons, Google Favicon API, and
//! HTML metadata parsing. It also handles local caching, resizing, and padding.

use crate::browser_option::sanitize_filename;
use crate::config::Config;
use image::{GenericImageView, ImageBuffer, ImageFormat, ImageReader, Rgba, imageops::FilterType};
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use serde::Deserialize;
use serde_json;
use std::error::Error;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

const MAX_ICON_SIZE: u32 = 256;
const EXTRA_PADDING: u32 = 2;

const THUMB_SIZE: u32 = 72;
const THUMB_PADDING: u32 = 4;
const MAX_THUMB_SIZE: u32 = THUMB_SIZE + THUMB_PADDING;
const WIKIMEDIA_API_URL: &str = "https://commons.wikimedia.org/w/api.php";

/// Container structure for the search result (Step 1 - outer wrapper).
#[derive(Deserialize, Debug)]
struct SearchResultContainer {
    query: SearchResult,
}

/// Structure holding the list of search results.
#[derive(Deserialize, Debug)]
struct SearchResult {
    search: Vec<SearchItem>,
}

/// Structure representing a single file found in the search.
#[derive(Deserialize, Debug)]
struct SearchItem {
    title: String,
}

/// Structures for image information (Step 2 - outer wrapper for image details).
#[derive(Deserialize, Debug)]
struct ImageInfoResponse {
    query: QueryData,
}

/// Structure containing the map of page IDs to PageData.
#[derive(Deserialize, Debug)]
struct QueryData {
    pages: std::collections::HashMap<String, PageData>,
}

/// Structure holding the detailed image information list for a specific page ID.
#[derive(Deserialize, Debug)]
struct PageData {
    imageinfo: Option<Vec<ImageInfo>>,
}

/// Structure holding the final URL and dimensions of the resized image.
#[derive(Deserialize, Debug)]
struct ImageInfo {
    #[serde(rename = "thumburl")]
    thumbnail_url: String,
}

/// Executes a two-step search on the Wikimedia Commons API to get a company logo URL.
///
/// # Parameters
///
/// * `client`: The reqwest blocking an HTTP client.
/// * `company_name`: The name of the company to search for.
/// * `size`: The desired width/height for the thumbnail in pixels.
///
/// # Returns
///
/// Returns `Ok(String)` with the direct URL to the icon image file, or an `Err` if the search fails.
fn get_wikimedia_logo_url_blocking(
    client: &Client,
    company_name: &str,
    size: u32,
) -> Result<String, Box<dyn Error>> {
    let search_term = format!("File:{} logo", company_name);
    let search_params = [
        ("action", "query"),
        ("list", "search"),
        ("srsearch", &search_term),
        ("srnamespace", "6"),
        ("format", "json"),
    ];

    let url_with_params = reqwest::Url::parse_with_params(WIKIMEDIA_API_URL, &search_params)?;
    let search_response_text = client.get(url_with_params).send()?.text()?;
    let search_result_container: SearchResultContainer =
        serde_json::from_str(&search_response_text)?;

    let file_title = search_result_container
        .query
        .search
        .into_iter()
        .next()
        .ok_or("No file found for the given company name on Wikimedia.")?
        .title;

    println!(
        "[DEBUG ICON_DOWNLOADER] Wikimedia: Found file title: {}",
        file_title
    );

    let size_str = size.to_string();
    let info_params = [
        ("action", "query"),
        ("titles", &file_title),
        ("prop", "imageinfo"),
        ("iiprop", "url"),
        ("iiurlwidth", &size_str),
        ("format", "json"),
    ];

    let url_with_params = reqwest::Url::parse_with_params(WIKIMEDIA_API_URL, &info_params)?;
    let info_response_text = client.get(url_with_params).send()?.text()?;
    let info_response: ImageInfoResponse = serde_json::from_str(&info_response_text)?;

    let page_data = info_response
        .query
        .pages
        .values()
        .next()
        .ok_or("Could not find page data in the Wikimedia response.")?;

    let thumbnail_url = page_data
        .imageinfo
        .as_ref()
        .and_then(|info_vec| info_vec.get(0))
        .map(|info| info.thumbnail_url.clone())
        .ok_or("Could not extract thumbnail URL from Wikimedia image info.")?;

    Ok(thumbnail_url)
}

/// Retrieves the path to the application's icon cache directory.
///
/// # Returns
///
/// Returns `Ok(PathBuf)` pointing to the icon cache directory.
pub fn get_icon_cache_dir() -> Result<PathBuf, Box<dyn Error>> {
    let data_dir = Config::get_base_config_dir().join("icons");

    fs::create_dir_all(&data_dir)?;
    Ok(data_dir)
}

/// Retrieves the path to the application's thumbnail cache directory.
///
/// # Returns
///
/// Returns `Ok(PathBuf)` pointing to the thumbnail cache directory.
pub fn get_thumb_cache_dir() -> Result<PathBuf, Box<dyn Error>> {
    let data_dir = Config::get_base_config_dir().join("thumbs");

    fs::create_dir_all(&data_dir)?;
    Ok(data_dir)
}

/// Parses HTML to find the best available icon URL from `<link>` tags.
///
/// # Parameters
///
/// * `document`: The parsed HTML document.
///
/// # Returns
///
/// An `Option<String>` containing the best icon URL found, or `None`.
fn find_link_icon_url(document: &Html) -> Option<String> {
    let selector = Selector::parse(
        r#"link[rel="icon"], link[rel="shortcut icon"], link[rel="apple-touch-icon"]"#,
    )
    .unwrap();

    let mut best_icon: Option<(String, u32)> = None;

    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("href") {
            let size_attr = element.value().attr("sizes");
            let size = size_attr
                .and_then(|s| s.split('x').next())
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(0);

            if size >= MAX_ICON_SIZE {
                return Some(href.to_string());
            }

            if size > best_icon.as_ref().map(|(_, s)| *s).unwrap_or(0) {
                best_icon = Some((href.to_string(), size));
            }
        }
    }

    best_icon.map(|(url, _)| url)
}

/// Resolves a potentially relative icon URL into an absolute HTTPS URL.
///
/// # Parameters
///
/// * `base_url`: The base URL of the source website.
/// * `relative_url`: The URL string found in the HTML.
///
/// # Returns
///
/// The absolute URL string.
fn normalize_icon_url(base_url: &str, relative_url: &str) -> String {
    if relative_url.starts_with("http") {
        return relative_url.to_string();
    }

    let base_uri = reqwest::Url::parse(base_url).ok();

    if let Some(uri) = base_uri {
        if let Ok(absolute_url) = uri.join(relative_url) {
            return absolute_url.to_string();
        }
    }

    let domain = base_url.split('/').nth(2).unwrap_or(base_url);
    if relative_url.starts_with('/') {
        format!("https://{}{}", domain, relative_url)
    } else {
        format!("https://{}/{}", domain, relative_url)
    }
}

/// Centers an image within a transparent canvas of specified dimensions.
///
/// # Parameters
///
/// * `img`: The source image to be padded.
/// * `new_w`: The target width.
/// * `new_h`: The target height.
///
/// # Returns
///
/// A new `image::DynamicImage` with transparent padding.
fn add_transparent_padding(
    img: &image::DynamicImage,
    new_w: u32,
    new_h: u32,
) -> image::DynamicImage {
    let (w, h) = img.dimensions();

    let mut canvas = ImageBuffer::<Rgba<u8>, Vec<u8>>::new(new_w, new_h);

    let offset_x = (new_w - w) / 2;
    let offset_y = (new_h - h) / 2;

    for y in 0..h {
        for x in 0..w {
            let pixel = img.get_pixel(x, y);
            canvas.put_pixel(x + offset_x, y + offset_y, pixel);
        }
    }

    image::DynamicImage::ImageRgba8(canvas)
}

/// Determines if an image is a solid square based on its corner opacity.
///
/// # Parameters
///
/// * `img`: The RGBA image buffer to inspect.
///
/// # Returns
///
/// Returns `true` if the image is square and all four corners are fully opaque.
fn is_solid_square(img: &image::RgbaImage) -> bool {
    let (w, h) = img.dimensions();
    if w != h {
        return false;
    }

    let corners = [
        (0, 0),                 // Top-left
        (w - 1, 0),             // Top-right
        (0, h - 1),             // Bottom-left
        (w - 1, h - 1),         // Bottom-right
    ];

    // If all four corners are fully opaque (Alpha == 255), it's a solid square
    corners.iter().all(|&(x, y)| {
        let pixel = img.get_pixel(x, y);
        pixel[3] == 255
    })
}

/// Applies a circular mask to the image, making it round with smooth edges.
///
/// # Parameters
///
/// * `img`: The source dynamic image to be transformed.
///
/// # Behavior
///
/// The function calculates the radius based on the smallest dimension and iterates
/// through each pixel, setting the alpha channel to 0 for pixels outside the radius.
/// A simple antialiasing step is applied to the border for a smoother finish.
///
/// # Returns
///
/// A new `image::DynamicImage` in RGBA8 format with a circular crop.
fn make_icon_round(img: &image::DynamicImage) -> image::DynamicImage {
    let (w, h) = img.dimensions();
    let radius = w.min(h) as f32 / 2.0;
    let center_x = w as f32 / 2.0;
    let center_y = h as f32 / 2.0;

    let mut rgba_img = img.to_rgba8();

    for (x, y, pixel) in rgba_img.enumerate_pixels_mut() {
        let dx = x as f32 + 0.5 - center_x;
        let dy = y as f32 + 0.5 - center_y;
        let distance = (dx * dx + dy * dy).sqrt();

        // Smooth antialiasing on the circle edge
        if distance > radius {
            pixel[3] = 0; // Transparent
        } else if distance > radius - 1.0 {
            let opacity = (radius - distance) * 255.0;
            pixel[3] = opacity as u8;
        }
    }

    image::DynamicImage::ImageRgba8(rgba_img)
}

/// Downloads, processes, and saves a favicon using prioritized strategies.
///
/// # Parameters
///
/// * `title`: The display name of the application.
/// * `url`: The destination web address.
/// * `use_wikimedia`: Whether to attempt searching Wikimedia Commons first.
///
/// # Returns
///
/// Returns `Ok(PathBuf)` with the path to the saved PNG icon on success.
pub fn download_favicon_and_get_path(
    title: &str,
    url: &str,
    use_wikimedia: bool,
) -> Result<PathBuf, Box<dyn Error>> {
    let user_agent = "WebSynap FaviconDownloader/1.0 (m10ferrari1200@gmail.com) Favicon retrieval utility; adhering to https://w.wiki/4wJS";
    let client = Client::builder().user_agent(user_agent).build()?;
    let cache_dir = get_icon_cache_dir()?;
    let thumb_dir = get_thumb_cache_dir()?;

    let icon_file_name = format!("{}.png", sanitize_filename(title, true));
    let final_icon_path = cache_dir.join(icon_file_name.clone());
    let final_thumb_path = thumb_dir.join(icon_file_name);

    let mut icon_url: Option<String> = None;
    let domain = reqwest::Url::parse(url)
        .map(|u| u.domain().map(|d| d.to_string()))
        .ok()
        .flatten();

    // --------------------------------------------------------
    // 1. WIKIMEDIA COMMONS API (NEW PRIORITY)
    // --------------------------------------------------------
    if use_wikimedia && icon_url.is_none() {
        if let Some(_) = domain.clone() {
            let company_name_search = sanitize_filename(title, true).replace('_', " ");
            match get_wikimedia_logo_url_blocking(&client, &company_name_search, MAX_ICON_SIZE) {
                Ok(wikimedia_url) => {
                    println!("[DEBUG ICON_DOWNLOADER] Icon found via Wikimedia Commons API.");
                    icon_url = Some(wikimedia_url);
                }
                Err(e) => {
                    eprintln!("[WARNING ICON_DOWNLOADER] Wikimedia search failed: {}", e);
                }
            }
        }
    }

    // --------------------------------------------------------
    // 2. GOOGLE FAVICON API
    // --------------------------------------------------------
    if icon_url.is_none() {
        if let Some(d) = domain.clone() {
            let google_api_url = format!(
                "https://www.google.com/s2/favicons?sz={}&domain={}",
                MAX_ICON_SIZE, d
            );

            if let Ok(response) = client.get(&google_api_url).send() {
                if response.status().is_success() && response.content_length().unwrap_or(0) > 1024 {
                    println!("[DEBUG ICON_DOWNLOADER] Icon found via Google API.");
                    icon_url = Some(google_api_url);
                }
            }
        }
    }

    // --------------------------------------------------------
    // 3. HTML LINK TAGS
    // --------------------------------------------------------
    if icon_url.is_none() {
        if let Ok(response) = client.get(url).send() {
            if response.status().is_success() {
                let html_content = response.text()?;
                let document = Html::parse_document(&html_content);
                icon_url =
                    find_link_icon_url(&document).map(|rel_url| normalize_icon_url(url, &rel_url));

                if icon_url.is_some() {
                    println!("[DEBUG ICON_DOWNLOADER] Icon found via HTML <link> tags.");
                }
            }
        }
    }

    // --------------------------------------------------------
    // 4. /favicon.ico FALLBACK
    // --------------------------------------------------------
    if icon_url.is_none() {
        if let Some(d) = domain.clone() {
            icon_url = Some(format!("https://{}/favicon.ico", d));
            println!("[DEBUG ICON_DOWNLOADER] Icon trying default /favicon.ico path.");
        }
    }

    if let Some(url_to_download) = icon_url {
        match client.get(&url_to_download).send() {
            Ok(response) if response.status().is_success() => {
                let bytes = response.bytes()?;
                let reader = ImageReader::new(Cursor::new(&bytes)).with_guessed_format()?;

                let img = match reader.decode() {
                    Ok(i) => i,
                    Err(_) => ImageReader::with_format(Cursor::new(&bytes), ImageFormat::Ico)
                        .decode()
                        .map_err(|e| format!("Error decoding image (ICO fallback): {}", e))?,
                };

                let (original_w, original_h) = img.dimensions();

                let mut processed_icon = if original_w > MAX_ICON_SIZE || original_h > MAX_ICON_SIZE {
                    println!(
                        "[DEBUG ICON_DOWNLOADER] Resizing icon to {}x{}.",
                        MAX_ICON_SIZE, MAX_ICON_SIZE
                    );
                    img.resize(MAX_ICON_SIZE, MAX_ICON_SIZE, FilterType::Lanczos3)
                } else {
                    img.clone()
                };

                let icon_rgba = processed_icon.to_rgba8();
                if is_solid_square(&icon_rgba) {
                    println!("[DEBUG ICON_DOWNLOADER] Square icon detected, making it round.");
                    processed_icon = make_icon_round(&processed_icon);
                }

                let icon_output_size = processed_icon.width();
                let final_icon_canvas_size = icon_output_size + EXTRA_PADDING * 2;

                let padded_icon = add_transparent_padding(
                    &processed_icon,
                    final_icon_canvas_size,
                    final_icon_canvas_size,
                );

                padded_icon
                    .to_rgba8()
                    .save_with_format(&final_icon_path, ImageFormat::Png)?;
                println!(
                    "[DEBUG ICON_DOWNLOADER] Icon downloaded and saved to: {}",
                    final_icon_path.display()
                );

                let mut resized_thumb = img.resize(THUMB_SIZE, THUMB_SIZE, FilterType::Lanczos3);
                if is_solid_square(&icon_rgba) {
                    resized_thumb = make_icon_round(&resized_thumb);
                }
                let padded_thumb = add_transparent_padding(
                    &resized_thumb,
                    MAX_THUMB_SIZE,
                    MAX_THUMB_SIZE,
                );

                padded_thumb
                    .to_rgba8()
                    .save_with_format(&final_thumb_path, ImageFormat::Png)?;
                println!(
                    "[DEBUG ICON_DOWNLOADER] Thumbnail saved to: {}",
                    final_thumb_path.display()
                );

                return Ok(final_thumb_path);
            }
            Err(e) => {
                eprintln!(
                    "[WARNING ICON_DOWNLOADER] Failed to download icon from '{}': {}",
                    url_to_download, e
                );
            }
            _ => {
                eprintln!(
                    "[WARNING ICON_DOWNLOADER] Icon URL '{}' did not return success.",
                    url_to_download
                );
            }
        }
    }

    eprintln!("[WARNING ICON_DOWNLOADER] Could not find a valid icon. Using generic icon.");
    Err(format!("Could not download favicon for: {}", url).into())
}

/// Removes the icon and thumbnail files from disk for a given link title.
///
/// # Parameters
///
/// * `link_title`: The title of the link whose icons should be removed.
///
/// # Returns
///
/// Returns `Ok(())` on success or an `std::io::Error` if removal fails.
pub fn remove_icon_from_disk(link_title: &str) -> Result<(), std::io::Error> {
    let sanitized = sanitize_filename(link_title, true);

    if let Ok(thumbs_dir) = get_thumb_cache_dir() {
        let thumb_path = thumbs_dir.join(format!("{}.png", sanitized));
        if thumb_path.exists() {
            fs::remove_file(thumb_path)?;
        }
    }

    if let Ok(icons_dir) = get_icon_cache_dir() {
        let icon_path = icons_dir.join(format!("{}.png", sanitized));
        if icon_path.exists() {
            fs::remove_file(icon_path)?;
        }
    }

    Ok(())
}

/// Renames the icon and thumbnail files on disk when a link is renamed.
///
/// # Parameters
///
/// * `old_title`: The current link title.
/// * `new_title`: The new link title.
///
/// # Returns
///
/// Returns `Ok(())` on success or an `std::io::Error` if renaming fails.
pub fn rename_icon_on_disk(old_title: &str, new_title: &str) -> Result<(), std::io::Error> {
    let old_sanitized = sanitize_filename(old_title, true);
    let new_sanitized = sanitize_filename(new_title, true);

    if let Ok(thumbs_dir) = get_thumb_cache_dir() {
        let old_thumb_path = thumbs_dir.join(format!("{}.png", old_sanitized));
        let new_thumb_path = thumbs_dir.join(format!("{}.png", new_sanitized));

        if old_thumb_path.exists() && old_thumb_path != new_thumb_path {
            fs::rename(old_thumb_path, new_thumb_path)?;
        }
    }

    if let Ok(icons_dir) = get_icon_cache_dir() {
        let old_icon_path = icons_dir.join(format!("{}.png", old_sanitized));
        let new_icon_path = icons_dir.join(format!("{}.png", new_sanitized));

        if old_icon_path.exists() && old_icon_path != new_icon_path {
            fs::rename(old_icon_path, new_icon_path)?;
        }
    }

    Ok(())
}
