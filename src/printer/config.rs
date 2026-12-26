//! # Printer Configuration
//!
//! This module defines hardware specifications for supported thermal printers.
//!
//! ## Supported Printers
//!
//! | Model | Width (dots) | Resolution | Band Height | Protocol |
//! |-------|--------------|------------|-------------|----------|
//! | TSP650II | 576 | 203 DPI | 24 rows | StarPRNT |
//! | RPP02N | 384 | 203 DPI | 24 rows | ESC/POS |
//!
//! ## Usage
//!
//! ```
//! use estrella::printer::PrinterConfig;
//!
//! let config = PrinterConfig::TSP650II;
//! println!("Print width: {} dots ({} bytes)",
//!          config.width_dots,
//!          config.width_bytes);
//! ```

/// Command language spoken by the thermal printer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    StarPrnt,
    EscPos,
}

/// # Printer Configuration
///
/// Defines the hardware characteristics of a thermal printer.
#[derive(Debug, Clone, Copy)]
pub struct PrinterConfig {
    /// Printer model name
    pub name: &'static str,

    /// Maximum print width in dots (pixels)
    pub width_dots: u16,

    /// Print width in bytes (width_dots / 8)
    pub width_bytes: u16,

    /// Resolution in dots per inch
    pub dpi: u16,

    /// Band height for ESC k command (always 24 for StarPRNT)
    pub band_height: u16,

    /// Maximum rows per raster chunk (for Bluetooth/serial buffer limits)
    pub max_chunk_rows: u16,

    /// Command protocol spoken by the printer
    pub protocol: Protocol,

    /// Whether the printer has a built-in automatic paper cutter
    pub has_cutter: bool,
}

impl PrinterConfig {
    /// # Star TSP650II Configuration
    ///
    /// 80mm paper width thermal receipt printer.
    pub const TSP650II: Self = Self {
        name: "Star TSP650II",
        width_dots: 576,
        width_bytes: 72,
        dpi: 203,
        band_height: 24,
        max_chunk_rows: 256,
        protocol: Protocol::StarPrnt,
        has_cutter: true,
    };

    /// # Rongta RPP02N Configuration
    ///
    /// 58mm mobile thermal printer, ESC/POS compatible.
    /// Print width 48mm = 384 dots at 203 DPI.
    pub const RPP02N: Self = Self {
        name: "Rongta RPP02N",
        width_dots: 384,
        width_bytes: 48,
        dpi: 203,
        band_height: 24,
        max_chunk_rows: 128,
        protocol: Protocol::EscPos,
        has_cutter: false,
    };

    /// Calculate dots per millimeter
    #[inline]
    pub fn dots_per_mm(&self) -> f32 {
        self.dpi as f32 / 25.4
    }

    /// Calculate print width in millimeters
    #[inline]
    pub fn width_mm(&self) -> f32 {
        self.width_dots as f32 / self.dots_per_mm()
    }

    /// Convert millimeters to dots
    #[inline]
    pub fn mm_to_dots(&self, mm: f32) -> u16 {
        (mm * self.dots_per_mm()).round() as u16
    }

    /// Convert dots to millimeters
    #[inline]
    pub fn dots_to_mm(&self, dots: u16) -> f32 {
        dots as f32 / self.dots_per_mm()
    }
}

impl Default for PrinterConfig {
    fn default() -> Self {
        Self::TSP650II
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tsp650ii_dimensions() {
        let config = PrinterConfig::TSP650II;
        assert_eq!(config.width_dots, 576);
        assert_eq!(config.width_bytes, 72);
        assert_eq!(config.width_dots, config.width_bytes * 8);
        assert_eq!(config.protocol, Protocol::StarPrnt);
        assert!(config.has_cutter);
    }

    #[test]
    fn test_dots_per_mm() {
        let config = PrinterConfig::TSP650II;
        let dpmm = config.dots_per_mm();
        assert!((dpmm - 8.0).abs() < 0.1);
    }

    #[test]
    fn test_width_mm() {
        let config = PrinterConfig::TSP650II;
        let width = config.width_mm();
        assert!((width - 72.0).abs() < 1.0);
    }

    #[test]
    fn test_mm_to_dots() {
        let config = PrinterConfig::TSP650II;
        let dots = config.mm_to_dots(10.0);
        assert!((dots as i32 - 80).abs() < 2);
    }

    #[test]
    fn test_dots_to_mm() {
        let config = PrinterConfig::TSP650II;
        let mm = config.dots_to_mm(80);
        assert!((mm - 10.0).abs() < 0.5);
    }

    #[test]
    fn test_rpp02n_dimensions() {
        let config = PrinterConfig::RPP02N;
        assert_eq!(config.width_dots, 384);
        assert_eq!(config.width_bytes, 48);
        assert_eq!(config.width_dots, config.width_bytes * 8);
        assert!((config.width_mm() - 48.0).abs() < 1.0);
        assert_eq!(config.protocol, Protocol::EscPos);
        assert!(!config.has_cutter);
    }

    #[test]
    fn test_default_is_tsp650ii() {
        let default = PrinterConfig::default();
        assert_eq!(default.name, PrinterConfig::TSP650II.name);
    }
}