//! Provider-neutral chat types the agent loop speaks; each backend maps them to its wire format.

use craft_anything_evidence::ToolError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// One piece of a message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    Text {
        text: String,
    },
    /// Model reasoning. Kept verbatim (with its signature) and replayed on tool turns.
    Thinking {
        thinking: String,
        signature: String,
    },
    RedactedThinking {
        data: String,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    /// What the server attached to the tool call `tool_use_id`, sent back with it unchanged
    /// (Gemini's thought signature: a call without it is refused).
    ToolExtra {
        tool_use_id: String,
        extra: Value,
    },
    ToolResult {
        tool_use_id: String,
        content: String,
        is_error: bool,
    },
    /// A picture shown to the model, in a person's message. Its bytes live only in memory: a
    /// saved transcript keeps `name`, and a resumed conversation sends [`Block::image_note`] in
    /// its place, so a dozen screenshots don't grow the file that's rewritten after every turn.
    /// Make one with [`Block::image`] or [`Block::image_file`].
    Image {
        /// `image/png`, `image/jpeg`, `image/gif` or `image/webp`, read from the bytes.
        media_type: String,
        /// What the picture is, for the note that replaces it (a file name or a few words).
        name: String,
        /// The bytes, base64-encoded; empty once saved and loaded again.
        #[serde(skip)]
        data: String,
    },
}

/// The largest picture sent to a model, in bytes: base64 makes it 5 MB, the most Anthropic
/// takes for one picture (OpenAI-style servers take more).
pub const MAX_IMAGE_BYTES: usize = 3_750_000;

/// Maximum bytes read from disk for an oversized picture before shrinking it.
const MAX_IMAGE_FILE_BYTES: usize = 32 * 1024 * 1024;

/// Maximum width or height allowed when decoding an oversized picture.
const MAX_DECODE_DIMENSION: u32 = 16_384;

/// Maximum decoded RGBA working-set bytes (256 MiB) allowed when shrinking an oversized picture.
const MAX_DECODE_PIXELS_BYTES: u64 = 256 << 20;

/// Maximum width or height targeted when shrinking an oversized picture.
const SHRINK_MAX_DIMENSION: u32 = 8_000;

/// Most pictures a single request may include.
pub const MAX_REQUEST_IMAGES: usize = 20;

/// Most decoded picture bytes a single request may include across all its pictures.
pub const MAX_REQUEST_IMAGE_BYTES: usize = 15_000_000;

/// Limits a request's pictures must fit before it is sent to a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageLimits {
    pub max_count: usize,
    pub max_total_bytes: usize,
    pub max_image_bytes: usize,
    pub max_dimension: u32,
}

impl ImageLimits {
    /// Request-level bounds applied before a request reaches any builder or provider.
    pub const REQUEST: Self =
        Self { max_count: MAX_REQUEST_IMAGES, max_total_bytes: MAX_REQUEST_IMAGE_BYTES, max_image_bytes: MAX_IMAGE_BYTES, max_dimension: 8_000 };
}

/// Read `(width, height)` from a PNG, JPEG, GIF or WebP header, or `None` when the bytes are
/// too short or lack a dimension header.
pub fn image_dimensions(media_type: &str, bytes: &[u8]) -> Option<(u32, u32)> {
    match media_type {
        "image/png" => {
            if bytes.len() >= 24 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") && &bytes[12..16] == b"IHDR" {
                let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
                let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
                Some((w, h))
            } else {
                None
            }
        }
        "image/gif" => {
            if bytes.len() >= 10 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
                let w = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
                let h = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
                Some((w, h))
            } else {
                None
            }
        }
        "image/jpeg" => {
            if !bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
                return None;
            }
            let mut pos = 2;
            while pos < bytes.len() {
                if bytes[pos] != 0xFF {
                    pos += 1;
                    continue;
                }
                while pos < bytes.len() && bytes[pos] == 0xFF {
                    pos += 1;
                }
                if pos >= bytes.len() {
                    break;
                }
                let marker = bytes[pos];
                pos += 1;
                if marker == 0x00 || marker == 0x01 || marker == 0xD8 || marker == 0xD9 || (0xD0..=0xD7).contains(&marker) {
                    continue;
                }
                if pos + 2 > bytes.len() {
                    break;
                }
                let seg_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                if seg_len < 2 || pos + seg_len > bytes.len() {
                    break;
                }
                if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) && seg_len >= 7 {
                    let h = u16::from_be_bytes([bytes[pos + 3], bytes[pos + 4]]) as u32;
                    let w = u16::from_be_bytes([bytes[pos + 5], bytes[pos + 6]]) as u32;
                    return Some((w, h));
                }
                pos += seg_len;
            }
            None
        }
        "image/webp" => {
            if bytes.len() < 16 || !bytes.starts_with(b"RIFF") || &bytes[8..12] != b"WEBP" {
                return None;
            }
            match &bytes[12..16] {
                b"VP8 " if bytes.len() >= 30 && bytes[23..26] == [0x9D, 0x01, 0x2A] => {
                    let w = (u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF) as u32;
                    let h = (u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF) as u32;
                    Some((w, h))
                }
                b"VP8L" if bytes.len() >= 25 && bytes[20] == 0x2F => {
                    let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
                    Some(((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1))
                }
                b"VP8X" if bytes.len() >= 30 => {
                    let w = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]) + 1;
                    let h = u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]) + 1;
                    Some((w, h))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Reject a request's live pictures when they exceed `limits` (count, per-picture bytes,
/// aggregate bytes, or dimensions). Resumed/trimmed pictures with empty `data` are sent as text
/// notes and do not count.
pub fn validate_request_images(messages: &[Msg], limits: ImageLimits) -> Result<(), ToolError> {
    use base64::Engine as _;
    let mut count = 0usize;
    let mut total_bytes = 0usize;
    for msg in messages {
        for block in &msg.blocks {
            let Block::Image { media_type, name, data } = block else { continue };
            if data.is_empty() {
                continue;
            }
            count += 1;
            if count > limits.max_count {
                return Err(ToolError::invalid(format!("This request has {count} pictures, more than the {} a request may include.", limits.max_count))
                    .with_remediation("Send fewer pictures in one request."));
            }
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data)
                .map_err(|_| ToolError::invalid(format!("{name} has invalid base64 picture data.")))?;
            if bytes.len() > limits.max_image_bytes {
                return Err(ToolError::invalid(format!(
                    "{name} is more than the {} MB a picture shown to this model may be.",
                    limits.max_image_bytes as f64 / 1_000_000.0
                ))
                .with_remediation("Use a smaller picture: a lower resolution, or a JPEG."));
            }
            total_bytes = total_bytes.saturating_add(bytes.len());
            if total_bytes > limits.max_total_bytes {
                return Err(ToolError::invalid(format!(
                    "This request's pictures total {:.2} MB, more than the {} MB a request may include.",
                    total_bytes as f64 / 1_000_000.0,
                    limits.max_total_bytes as f64 / 1_000_000.0
                ))
                .with_remediation("Send fewer or smaller pictures in one request."));
            }
            if let Some((w, h)) = image_dimensions(media_type, &bytes)
                && (w > limits.max_dimension || h > limits.max_dimension)
            {
                return Err(ToolError::invalid(format!("{name} is {w}x{h} pixels, larger than this model's {} px limit.", limits.max_dimension))
                    .with_remediation("Resize the picture to fit within the model's dimension limit."));
            }
        }
    }
    Ok(())
}

/// About how many tokens a picture takes in a model's context (a screenshot of about 1,100 ×
/// 1,100 at Anthropic's 750 pixels a token; local vision models are in the same range).
pub const IMAGE_TOKENS: u64 = 1_600;

/// The kind of picture `bytes` hold, read from their first bytes, or `None` for anything else.
pub fn image_media_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()) {
        Some("image/webp")
    } else {
        None
    }
}

fn oversized_image_error(name: &str) -> ToolError {
    ToolError::invalid(format!("{name} is more than the {} MB a picture shown to a model may be.", MAX_IMAGE_BYTES as f64 / 1_000_000.0))
        .with_remediation("Use a smaller picture: a lower resolution, or a JPEG.")
}

fn encode_image_candidate(img: &image::DynamicImage, use_jpeg: bool, quality: u8) -> Option<(&'static str, Vec<u8>)> {
    let mut out = Vec::new();
    if use_jpeg {
        let rgb = img.to_rgb8();
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
        rgb.write_with_encoder(encoder).ok()?;
        Some(("image/jpeg", out))
    } else {
        img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
        Some(("image/png", out))
    }
}

fn shrink_oversized_image(name: &str, media_type: &str, bytes: &[u8]) -> Result<(&'static str, Vec<u8>), ToolError> {
    if bytes.len() > MAX_IMAGE_FILE_BYTES {
        return Err(oversized_image_error(name));
    }
    let format = match media_type {
        "image/png" => image::ImageFormat::Png,
        "image/jpeg" => image::ImageFormat::Jpeg,
        "image/gif" => image::ImageFormat::Gif,
        "image/webp" => image::ImageFormat::WebP,
        _ => return Err(oversized_image_error(name)),
    };
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_DECODE_DIMENSION);
    limits.max_image_height = Some(MAX_DECODE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_PIXELS_BYTES);

    let mut dim_reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), format);
    dim_reader.limits(limits.clone());
    let (w, h) = dim_reader.into_dimensions().map_err(|_| oversized_image_error(name))?;
    if w == 0 || h == 0 || (w as u64).saturating_mul(h as u64).saturating_mul(4) > MAX_DECODE_PIXELS_BYTES {
        return Err(oversized_image_error(name));
    }

    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), format);
    reader.limits(limits);
    let mut img = reader.decode().map_err(|_| oversized_image_error(name))?;
    if img.width() > SHRINK_MAX_DIMENSION || img.height() > SHRINK_MAX_DIMENSION {
        img = img.resize(SHRINK_MAX_DIMENSION, SHRINK_MAX_DIMENSION, image::imageops::FilterType::Triangle);
    }

    let use_jpeg = !img.color().has_alpha();
    for step in 0..8 {
        let quality = if step < 2 { 85 } else { 75 };
        let Some((out_type, out)) = encode_image_candidate(&img, use_jpeg, quality) else {
            break;
        };
        if out.len() <= MAX_IMAGE_BYTES {
            return Ok((out_type, out));
        }
        let ratio = ((MAX_IMAGE_BYTES as f64) / (out.len() as f64)).sqrt() * 0.9;
        let scale = ratio.clamp(0.25, 0.8);
        let next_w = ((img.width() as f64 * scale).round() as u32).max(1);
        let next_h = ((img.height() as f64 * scale).round() as u32).max(1);
        if next_w == img.width() && next_h == img.height() {
            break;
        }
        img = img.resize_exact(next_w, next_h, image::imageops::FilterType::Triangle);
    }
    Err(oversized_image_error(name))
}

impl Block {
    /// A picture from its bytes, refused when it isn't a PNG, JPEG, GIF or WebP, or shrinks it
    /// with bounded decode/resize when it is larger than [`MAX_IMAGE_BYTES`].
    pub fn image(name: impl Into<String>, bytes: &[u8]) -> Result<Block, ToolError> {
        use base64::Engine as _;
        let name = name.into();
        let Some(media_type) = image_media_type(bytes) else {
            return Err(ToolError::invalid(format!("{name} isn't a PNG, JPEG, GIF or WebP picture, so it can't be shown to the model."))
                .with_remediation("Save it as a PNG or JPEG and try again."));
        };
        if bytes.len() > MAX_IMAGE_BYTES {
            let (shrunk_type, shrunk_bytes) = shrink_oversized_image(&name, media_type, bytes)?;
            return Ok(Block::Image {
                media_type: shrunk_type.into(),
                name,
                data: base64::engine::general_purpose::STANDARD.encode(&shrunk_bytes),
            });
        }
        Ok(Block::Image { media_type: media_type.into(), name, data: base64::engine::general_purpose::STANDARD.encode(bytes) })
    }

    /// A picture read from `path`, named by its file name. Reads at most one byte more than
    /// [`MAX_IMAGE_FILE_BYTES`], so a huge file is refused without being loaded.
    pub fn image_file(path: &std::path::Path) -> Result<Block, ToolError> {
        use std::io::Read as _;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "the picture".into());
        let file = std::fs::File::open(path).map_err(|e| ToolError::io(format!("couldn't open {name}"), e))?;
        let mut bytes = Vec::new();
        file.take(MAX_IMAGE_FILE_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|e| ToolError::io(format!("couldn't read {name}"), e))?;
        if bytes.len() > MAX_IMAGE_FILE_BYTES {
            return Err(oversized_image_error(&name));
        }
        Block::image(name, &bytes)
    }

    /// What a model is sent in place of a picture whose bytes aren't here (a resumed or trimmed
    /// conversation).
    pub fn image_note(name: &str) -> String {
        format!("[A picture was shown here ({name}); it isn't kept once the conversation is saved or shortened.]")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Msg {
    pub role: Speaker,
    pub blocks: Vec<Block>,
}

impl Msg {
    pub fn user_text(t: impl Into<String>) -> Self {
        Msg { role: Speaker::User, blocks: vec![Block::Text { text: t.into() }] }
    }

    pub fn text(&self) -> String {
        self.blocks
            .iter()
            .filter_map(|b| match b {
                Block::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }

    pub fn tool_uses(&self) -> Vec<(String, String, Value)> {
        self.blocks
            .iter()
            .filter_map(|b| match b {
                Block::ToolUse { id, name, input } => Some((id.clone(), name.clone(), input.clone())),
                _ => None,
            })
            .collect()
    }
}

/// A tool as offered to the model.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolDef {
    pub name: String,
    pub description: String,
    pub schema: Value,
}

/// Shared thinking levels for API backends and agent CLI variants, ordered least to most.
/// Claude maps unsupported levels down with [`Effort::within`]; OpenCode requires the exact
/// variant in its live catalogue. The `effort` and `cli_thinking` settings remain independent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Effort {
    None,
    Minimal,
    Low,
    #[default]
    Medium,
    High,
    /// Longer-horizon work than `high`.
    Xhigh,
    /// The deepest reasoning, with no limit on tokens spent.
    Max,
}

impl Effort {
    /// The API/Claude levels, least to most.
    pub const ALL: [Effort; 5] = [Effort::Low, Effort::Medium, Effort::High, Effort::Xhigh, Effort::Max];

    pub const CLI_ALL: [Effort; 7] = [Effort::None, Effort::Minimal, Effort::Low, Effort::Medium, Effort::High, Effort::Xhigh, Effort::Max];

    /// The stable lowercase id used in settings, API requests and agent model references.
    pub fn as_str(self) -> &'static str {
        match self {
            Effort::None => "none",
            Effort::Minimal => "minimal",
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::Xhigh => "xhigh",
            Effort::Max => "max",
        }
    }

    /// Parse a known level, ignoring surrounding whitespace and case.
    pub fn parse(s: &str) -> Option<Effort> {
        let s = s.trim();
        Effort::CLI_ALL.into_iter().find(|e| e.as_str().eq_ignore_ascii_case(s))
    }

    /// The display label for this level in model pickers and validation messages.
    pub fn title(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Minimal => "Minimal",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Xhigh => "Xhigh",
            Self::Max => "Max",
        }
    }

    /// This level on a model that offers only `levels`: the nearest one at or below it (as Claude
    /// Code does), else the lowest it has. Unchanged when `levels` is empty.
    pub fn within(self, levels: &[Effort]) -> Effort {
        levels.iter().copied().filter(|l| *l <= self).max().or_else(|| levels.iter().copied().min()).unwrap_or(self)
    }
}

/// Why the model stopped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    EndTurn,
    ToolUse,
    MaxTokens,
    Refusal,
    PauseTurn,
    StopSequence,
    Other(String),
}

impl StopReason {
    pub fn parse(s: &str) -> StopReason {
        match s {
            "end_turn" | "stop" => StopReason::EndTurn,
            "tool_use" | "tool_calls" | "function_call" => StopReason::ToolUse,
            "max_tokens" | "length" => StopReason::MaxTokens,
            "refusal" | "content_filter" => StopReason::Refusal,
            "pause_turn" => StopReason::PauseTurn,
            "stop_sequence" => StopReason::StopSequence,
            other => StopReason::Other(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            StopReason::EndTurn => "end_turn",
            StopReason::ToolUse => "tool_use",
            StopReason::MaxTokens => "max_tokens",
            StopReason::Refusal => "refusal",
            StopReason::PauseTurn => "pause_turn",
            StopReason::StopSequence => "stop_sequence",
            StopReason::Other(s) => s,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
}

impl Usage {
    pub fn add(&mut self, o: Usage) {
        self.input_tokens = self.input_tokens.saturating_add(o.input_tokens);
        self.output_tokens = self.output_tokens.saturating_add(o.output_tokens);
        self.cache_read_tokens = self.cache_read_tokens.saturating_add(o.cache_read_tokens);
        self.cache_write_tokens = self.cache_write_tokens.saturating_add(o.cache_write_tokens);
    }
}

/// One request to a chat backend.
#[derive(Debug, Clone)]
pub struct TurnRequest<'a> {
    pub system: &'a str,
    pub messages: &'a [Msg],
    pub tools: &'a [ToolDef],
    pub effort: Effort,
    pub max_tokens: u32,
    pub tag: crate::requests::Tag,
}

/// One response.
#[derive(Debug, Clone, PartialEq)]
pub struct TurnResult {
    pub message: Msg,
    pub stop: StopReason,
    pub usage: Usage,
    pub model: String,
    /// A provider-specific instruction to send to the model before continuing.
    pub follow_up: Option<String>,
}

/// Streaming pieces while a turn is generated.
#[derive(Debug, Clone, PartialEq)]
pub enum Delta {
    Text(String),
    Thinking(String),
    /// A line for the feed about the request itself, not the model's words (a wait for its rate limit).
    Status(String),
}

/// Cooperative cancellation for a conversation.
#[derive(Debug, Clone, Default)]
pub struct Stop {
    stopped: Arc<AtomicBool>,
    tool: Option<craft_anything_engine::CancelToken>,
}

impl Stop {
    /// Link discovery to cancellation of the engine tool that owns it.
    pub fn for_tool(cancel: craft_anything_engine::CancelToken) -> Self {
        Self { tool: Some(cancel), ..Default::default() }
    }

    /// Request cancellation for every clone sharing this conversation's stop flag.
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
    }

    /// Clear a previous stop (at the start of the next message).
    pub fn reset(&self) {
        self.stopped.store(false, Ordering::SeqCst);
    }

    /// Whether the conversation or its owning engine tool has requested cancellation.
    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst) || self.tool.as_ref().is_some_and(|c| c.is_cancelled())
    }

    pub fn check(&self) -> Result<(), ToolError> {
        if self.is_stopped() { Err(ToolError::cancelled()) } else { Ok(()) }
    }
}

/// A model that can take one turn. Implemented by the HTTP backends (and fakes in tests).
pub trait ChatModel: Send {
    fn turn(&mut self, req: &TurnRequest<'_>, on_delta: &mut dyn FnMut(Delta), stop: &Stop) -> Result<TurnResult, ToolError>;
    /// Model id, for display, journal and pricing.
    fn model(&self) -> String;
    /// The context window its server says it has loaded, when it says one (see [`crate::window`]).
    /// Asked on the agent's worker, never on the UI thread.
    fn context_window(&self, _tag: &crate::requests::Tag) -> Option<crate::window::Window> {
        None
    }
    /// Whether the model sees pictures, when known from the server or provider.
    fn sees_pictures(&self, _tag: &crate::requests::Tag) -> Option<bool> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    #[test]
    fn a_pictures_kind_is_read_from_its_bytes() {
        assert_eq!(image_media_type(PNG), Some("image/png"));
        assert_eq!(image_media_type(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(image_media_type(b"GIF89a\x01\0"), Some("image/gif"));
        assert_eq!(image_media_type(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        for not in [b"".as_slice(), b"\x89PN", b"RIFF\0\0\0\0WAVE", b"RIFF\0\0\0\0WEB", b"<svg xmlns=", b"BM6\0\0\0"] {
            assert_eq!(image_media_type(not), None, "{not:?}");
        }
    }

    #[test]
    fn a_picture_is_refused_when_it_isnt_one_or_is_too_big() {
        let Block::Image { media_type, name, data } = Block::image("now.png", PNG).unwrap() else { panic!() };
        assert_eq!((media_type.as_str(), name.as_str()), ("image/png", "now.png"));
        assert_eq!(base64::engine::general_purpose::STANDARD.decode(&data).unwrap(), PNG);
        // The kind comes from the bytes, never the name.
        let e = Block::image("fake.png", b"not a picture").unwrap_err();
        assert!(e.message.contains("isn't a PNG, JPEG, GIF or WebP") && e.remediation.is_some(), "{e:?}");
        let mut big = PNG.to_vec();
        big.resize(MAX_IMAGE_BYTES, 0);
        assert!(Block::image("big.png", &big).is_ok(), "exactly the limit is taken");
        big.push(0);
        let e = Block::image("big.png", &big).unwrap_err();
        assert!(e.message.contains("more than the 3.75 MB"), "{e:?}");
        // Base64 of the largest picture fits Anthropic's 5 MB.
        assert!(MAX_IMAGE_BYTES.div_ceil(3) * 4 <= 5 * 1024 * 1024);
    }

    #[test]
    fn a_picture_file_is_read_up_to_the_limit_and_a_missing_one_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let small = dir.path().join("now.png");
        std::fs::write(&small, PNG).unwrap();
        assert!(matches!(Block::image_file(&small).unwrap(), Block::Image { name, .. } if name == "now.png"));
        let huge = dir.path().join("huge.png");
        let mut bytes = PNG.to_vec();
        bytes.resize(MAX_IMAGE_BYTES * 2, 0);
        std::fs::write(&huge, &bytes).unwrap();
        let e = Block::image_file(&huge).unwrap_err();
        assert_eq!(e.message, "huge.png is more than the 3.75 MB a picture shown to a model may be.");
        assert!(Block::image_file(&dir.path().join("gone.png")).is_err());
        assert!(Block::image_file(dir.path()).is_err(), "a folder isn't a picture");
    }

    #[test]
    fn a_saved_picture_keeps_its_name_but_not_its_bytes() {
        let msg = Msg { role: Speaker::User, blocks: vec![Block::Text { text: "Here:".into() }, Block::image("now.png", PNG).unwrap()] };
        let saved = serde_json::to_string(&msg).unwrap();
        assert!(saved.contains("\"name\":\"now.png\"") && !saved.contains("\"data\""), "{saved}");
        let back: Msg = serde_json::from_str(&saved).unwrap();
        assert_eq!(back.blocks[1], Block::Image { media_type: "image/png".into(), name: "now.png".into(), data: String::new() });
        assert_eq!(back.text(), "Here:", "a picture isn't text");
    }

    #[test]
    fn provider_request_rejects_excess_aggregate_image_bytes() {
        let mut big = PNG.to_vec();
        big.resize(MAX_IMAGE_BYTES, 0);
        // Each picture alone fits MAX_IMAGE_BYTES, but 5 of them exceed the aggregate request cap.
        let blocks = (0..5).map(|i| Block::image(format!("pic-{i}.png"), &big).unwrap()).collect();
        let msgs = [Msg { role: Speaker::User, blocks }];
        let req = TurnRequest { system: "S", messages: &msgs, tools: &[], effort: Effort::Low, max_tokens: 100, tag: Default::default() };

        let mut anthropic = crate::anthropic::Anthropic::new(Some("http://127.0.0.1:1"), "sk-test".into(), "claude-opus-5-5");
        let err = anthropic.turn(&req, &mut |_| {}, &Stop::default()).unwrap_err();
        assert_eq!(err.code, craft_anything_evidence::ErrorCode::BadInput, "Anthropic: {err:?}");

        let mut openai = crate::openai::OpenAi::compatible("Local", "http://127.0.0.1:1", None, "scripted");
        let err = openai.turn(&req, &mut |_| {}, &Stop::default()).unwrap_err();
        assert_eq!(err.code, craft_anything_evidence::ErrorCode::BadInput, "OpenAi: {err:?}");
    }

    #[test]
    fn request_image_bounds_reject_excess_count_and_provider_dimensions() {
        // Excess count is rejected even when total bytes are tiny.
        let blocks = (0..=MAX_REQUEST_IMAGES).map(|i| Block::image(format!("pic-{i}.png"), PNG).unwrap()).collect();
        let msgs = [Msg { role: Speaker::User, blocks }];
        let err = validate_request_images(&msgs, ImageLimits::REQUEST).unwrap_err();
        assert_eq!(err.code, craft_anything_evidence::ErrorCode::BadInput);
        assert!(err.message.contains("more than the 20"), "{err:?}");

        // Resumed (empty data) pictures do not count toward the limit.
        let resumed = (0..=MAX_REQUEST_IMAGES)
            .map(|i| Block::Image { media_type: "image/png".into(), name: format!("old-{i}.png"), data: String::new() })
            .collect();
        assert!(validate_request_images(&[Msg { role: Speaker::User, blocks: resumed }], ImageLimits::REQUEST).is_ok());

        // A PNG with 8001x100 exceeds Anthropic's 8000 px limit but fits OpenAI's 16384 px limit.
        let mut wide_png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        wide_png.extend_from_slice(&8_001u32.to_be_bytes());
        wide_png.extend_from_slice(&100u32.to_be_bytes());
        let wide_msg = [Msg { role: Speaker::User, blocks: vec![Block::image("wide.png", &wide_png).unwrap()] }];
        let err = validate_request_images(&wide_msg, crate::anthropic::IMAGE_LIMITS).unwrap_err();
        assert_eq!(err.code, craft_anything_evidence::ErrorCode::BadInput);
        assert!(err.message.contains("8001x100"), "{err:?}");
        assert!(validate_request_images(&wide_msg, crate::openai::IMAGE_LIMITS).is_ok());

        // A PNG with 16385x100 exceeds OpenAI's 16384 px limit too.
        let mut too_wide = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        too_wide.extend_from_slice(&16_385u32.to_be_bytes());
        too_wide.extend_from_slice(&100u32.to_be_bytes());
        let too_wide_msg = [Msg { role: Speaker::User, blocks: vec![Block::image("huge.png", &too_wide).unwrap()] }];
        assert_eq!(validate_request_images(&too_wide_msg, crate::openai::IMAGE_LIMITS).unwrap_err().code, craft_anything_evidence::ErrorCode::BadInput);
    }

    #[test]
    fn oversized_picture_is_resized_with_bounded_decode() {
        use std::io::Cursor;
        // Build a 4K (3840x2160) PNG with high-entropy pixels so the PNG exceeds MAX_IMAGE_BYTES.
        let (w, h) = (3840u32, 2160u32);
        let mut raw = Vec::with_capacity((w * h * 3) as usize);
        let mut state: u32 = 0x1234_5678;
        for _ in 0..(w * h) {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            raw.push((state >> 24) as u8);
            raw.push((state >> 16) as u8);
            raw.push((state >> 8) as u8);
        }
        let img = image::RgbImage::from_raw(w, h, raw).unwrap();
        let mut oversized_png = Vec::new();
        image::DynamicImage::ImageRgb8(img).write_to(&mut Cursor::new(&mut oversized_png), image::ImageFormat::Png).unwrap();
        assert!(oversized_png.len() > MAX_IMAGE_BYTES, "fixture must exceed MAX_IMAGE_BYTES, got {}", oversized_png.len());

        // 1. Block::image shrinks the oversized 4K PNG below MAX_IMAGE_BYTES.
        let Block::Image { media_type, name, data } = Block::image("screen-4k.png", &oversized_png).unwrap() else { panic!() };
        assert_eq!(name, "screen-4k.png");
        assert!(matches!(media_type.as_str(), "image/png" | "image/jpeg" | "image/webp" | "image/gif"), "unexpected media_type: {media_type}");
        let decoded_bytes = base64::engine::general_purpose::STANDARD.decode(&data).unwrap();
        assert!(decoded_bytes.len() <= MAX_IMAGE_BYTES, "shrunk image still too large: {}", decoded_bytes.len());
        let (out_w, out_h) = image_dimensions(&media_type, &decoded_bytes).unwrap();
        assert!(out_w > 0 && out_h > 0 && out_w <= 8_000 && out_h <= 8_000, "unexpected dimensions: {out_w}x{out_h}");

        // 2. Block::image_file also reads and shrinks an oversized decodable PNG on disk.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("screen-4k.png");
        std::fs::write(&path, &oversized_png).unwrap();
        let Block::Image { data: file_data, .. } = Block::image_file(&path).unwrap() else { panic!() };
        let file_bytes = base64::engine::general_purpose::STANDARD.decode(&file_data).unwrap();
        assert!(file_bytes.len() <= MAX_IMAGE_BYTES);

        // 3. Invalid oversized data is rejected without panicking.
        let mut corrupt = PNG.to_vec();
        corrupt.resize(MAX_IMAGE_BYTES + 1024, 0);
        assert!(Block::image("corrupt.png", &corrupt).is_err());

        // 4. Excessive pixel expansion (decompression bomb header: 20_000 x 20_000) is rejected before allocating.
        let mut bomb = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bomb.extend_from_slice(&20_000u32.to_be_bytes());
        bomb.extend_from_slice(&20_000u32.to_be_bytes());
        bomb.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit RGB
        bomb.resize(MAX_IMAGE_BYTES + 1024, 0);
        let err = Block::image("bomb.png", &bomb).unwrap_err();
        assert_eq!(err.code, craft_anything_evidence::ErrorCode::BadInput);
    }
}
