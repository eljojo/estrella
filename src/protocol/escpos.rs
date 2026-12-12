//! # ESC/POS Code Generation
//!
//! Converts IR programs to ESC/POS protocol bytes for 58mm/80mm ESC/POS printers
//! such as the Rongta RPP02N.

use crate::ir::{Op, Program};
use crate::printer::PrinterConfig;
use crate::protocol::text::{Alignment, Font};

/// Compile an IR program into ESC/POS bytes using the given printer config.
pub fn encode(program: &Program, config: &PrinterConfig) -> Vec<u8> {
    let mut out = Vec::new();
    let max_rows = config.max_chunk_rows.max(1) as usize;

    for op in &program.ops {
        match op {
            // ===== Printer Control =====
            Op::Init => {
                // ESC @ (Initialize printer)
                out.extend_from_slice(&[0x1B, 0x40]);
            }
            Op::Cut { partial } => {
                if config.has_cutter {
                    // GS V B n (Feed and cut)
                    let mode = if *partial { 0x01 } else { 0x00 };
                    out.extend_from_slice(&[0x1D, 0x56, 0x42, mode]);
                } else {
                    // Portable printers have a manual tear bar: feed 4 lines past the bar
                    out.extend_from_slice(&[0x1B, 0x64, 0x04]);
                }
            }
            Op::Feed { units } => {
                // StarPRNT units are 1/4mm; 203-DPI ESC/POS dots are 1/8mm (2 dots per unit)
                out.extend_from_slice(&[0x1B, 0x4A, units.saturating_mul(2)]);
            }

            // ===== Style Changes =====
            Op::SetAlign(align) => {
                let n = match align {
                    Alignment::Left => 0,
                    Alignment::Center => 1,
                    Alignment::Right => 2,
                };
                out.extend_from_slice(&[0x1B, 0x61, n]);
            }
            Op::SetFont(font) => {
                let n = match font {
                    Font::A => 0,
                    Font::B | Font::C => 1,
                };
                out.extend_from_slice(&[0x1B, 0x4D, n]);
            }
            Op::SetBold(enabled) => {
                out.extend_from_slice(&[0x1B, 0x45, u8::from(*enabled)]);
            }
            Op::SetUnderline(enabled) => {
                out.extend_from_slice(&[0x1B, 0x2D, u8::from(*enabled)]);
            }
            Op::SetInvert(enabled) => {
                out.extend_from_slice(&[0x1D, 0x42, u8::from(*enabled)]);
            }
            Op::SetSize { height, width } => {
                // In IR, 0 = 1x, 1 = 2x ... 7 = 8x, matching GS ! n bit layout
                let n = ((width & 0x07) << 4) | (height & 0x07);
                out.extend_from_slice(&[0x1D, 0x21, n]);
            }
            Op::SetExpandedWidth(mult) => {
                out.extend_from_slice(&[0x1D, 0x21, (mult & 0x07) << 4]);
            }
            Op::SetExpandedHeight(mult) => {
                out.extend_from_slice(&[0x1D, 0x21, mult & 0x07]);
            }
            Op::SetUpsideDown(enabled) => {
                out.extend_from_slice(&[0x1B, 0x7B, u8::from(*enabled)]);
            }
            Op::SetCodepage(page) => {
                out.extend_from_slice(&[0x1B, 0x74, *page]);
            }
            Op::ResetStyle => {
                out.extend_from_slice(&[
                    0x1B, 0x61, 0x00, // Left align
                    0x1B, 0x4D, 0x00, // Font A
                    0x1B, 0x45, 0x00, // Bold off
                    0x1B, 0x2D, 0x00, // Underline off
                    0x1D, 0x42, 0x00, // Invert off
                    0x1D, 0x21, 0x00, // 1x size
                    0x1B, 0x7B, 0x00, // Upside-down off
                ]);
            }

            // ===== Content =====
            Op::Text(s) => {
                out.extend(crate::protocol::cp437::encode(s));
            }
            Op::Newline => {
                out.push(0x0A);
            }
            Op::Raw(bytes) => {
                out.extend_from_slice(bytes);
            }

            // ===== Graphics =====
            Op::Raster {
                width,
                height,
                data,
            } => {
                // GS v 0 raster bit image, chunked to fit the printer's buffer
                let width_bytes = width.div_ceil(8) as usize;
                let total_height = *height as usize;

                let mut row_offset = 0;
                while row_offset < total_height {
                    let chunk_height = (total_height - row_offset).min(max_rows);
                    let byte_start = row_offset * width_bytes;
                    let byte_end = (byte_start + chunk_height * width_bytes).min(data.len());
                    let x = (width_bytes as u16).to_le_bytes();
                    let y = (chunk_height as u16).to_le_bytes();

                    out.extend_from_slice(&[0x1D, 0x76, 0x30, 0x00, x[0], x[1], y[0], y[1]]);
                    out.extend_from_slice(&data[byte_start..byte_end]);
                    row_offset += chunk_height;
                }
            }
            Op::Band { width_bytes, data } => {
                let band_size = *width_bytes as usize * 24;
                let x = (*width_bytes as u16).to_le_bytes();
                let y = 24u16.to_le_bytes();

                for chunk in data.chunks(band_size) {
                    out.extend_from_slice(&[0x1D, 0x76, 0x30, 0x00, x[0], x[1], y[0], y[1]]);
                    if chunk.len() == band_size {
                        out.extend_from_slice(chunk);
                    } else {
                        let mut padded = chunk.to_vec();
                        padded.resize(band_size, 0x00);
                        out.extend_from_slice(&padded);
                    }
                    // Feed 3mm (24 dots at 203 DPI)
                    out.extend_from_slice(&[0x1B, 0x4A, 24]);
                }
            }

            // ===== Position =====
            Op::SetAbsolutePosition(dots) => {
                let pos = dots.to_le_bytes();
                out.extend_from_slice(&[0x1B, 0x24, pos[0], pos[1]]);
            }

            // Unsupported/StarPRNT-only ops are skipped safely
            _ => {}
        }
    }

    out
}