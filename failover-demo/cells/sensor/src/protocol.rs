//! RuuviTag RAWv2 (format 5), manufacturer ID 0x0499.
//! Cross-checked against examples/ble/adapter-ruuvitag-pro/src/protocol.rs.
//! The SDK has already stripped the two manufacturer-ID bytes.
//! Specification and test vectors:
//! https://docs.ruuvi.com/communication/bluetooth-advertisements/data-format-5-rawv2

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measurement {
    pub temperature_c: f32,
    pub humidity_percent: f32,
    pub voltage_v: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    TooShort,
    UnsupportedFormat,
    MissingMeasurement,
    InvalidHumidity,
}

pub fn parse_measurement(payload: &[u8]) -> Result<Measurement, ParseError> {
    if payload.len() < 24 {
        return Err(ParseError::TooShort);
    }

    if payload[0] != 5 {
        return Err(ParseError::UnsupportedFormat);
    }

    let temperature = i16::from_be_bytes([payload[1], payload[2]]);
    let humidity = u16::from_be_bytes([payload[3], payload[4]]);
    let power = u16::from_be_bytes([payload[13], payload[14]]);
    let voltage = power >> 5;

    if temperature == i16::MIN || humidity == u16::MAX || voltage == 0x07ff {
        return Err(ParseError::MissingMeasurement);
    }

    if humidity > 40_000 {
        return Err(ParseError::InvalidHumidity);
    }

    Ok(Measurement {
        temperature_c: f32::from(temperature) * 0.005,
        humidity_percent: f32::from(humidity) * 0.0025,
        voltage_v: f32::from(voltage + 1600) / 1000.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Official Ruuvi valid-data test vector (manufacturer ID excluded).
    const VALID: [u8; 24] = [
        0x05, 0x12, 0xfc, 0x53, 0x94, 0xc3, 0x7c, 0x00, 0x04, 0xff, 0xfc, 0x04, 0x0c, 0xac, 0x36,
        0x42, 0x00, 0xcd, 0xcb, 0xb8, 0x33, 0x4c, 0x88, 0x4f,
    ];

    #[test]
    fn decodes_official_ruuvi_vector() {
        let m = parse_measurement(&VALID).unwrap();
        assert!((m.temperature_c - 24.3).abs() < 0.001);
        assert!((m.humidity_percent - 53.49).abs() < 0.001);
        assert!((m.voltage_v - 2.977).abs() < 0.001);
    }

    #[test]
    fn decodes_negative_temperature() {
        let mut p = VALID;
        p[1..3].copy_from_slice(&(-1000i16).to_be_bytes());
        assert!((parse_measurement(&p).unwrap().temperature_c + 5.0).abs() < 0.001);
    }

    #[test]
    fn rejects_short_packet() {
        assert_eq!(parse_measurement(&VALID[..23]), Err(ParseError::TooShort));
    }

    #[test]
    fn rejects_other_formats() {
        let mut p = VALID;
        p[0] = 3;
        assert_eq!(parse_measurement(&p), Err(ParseError::UnsupportedFormat));
    }

    #[test]
    fn rejects_unavailable_fields() {
        for (offset, bytes) in [(1, [0x80, 0x00]), (3, [0xff, 0xff]), (13, [0xff, 0xe0])] {
            let mut p = VALID;
            p[offset..offset + 2].copy_from_slice(&bytes);
            assert_eq!(parse_measurement(&p), Err(ParseError::MissingMeasurement));
        }
    }

    #[test]
    fn rejects_humidity_above_one_hundred_percent() {
        let mut p = VALID;
        p[3..5].copy_from_slice(&40001u16.to_be_bytes());
        assert_eq!(parse_measurement(&p), Err(ParseError::InvalidHumidity));
    }
}
