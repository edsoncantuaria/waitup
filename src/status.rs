//! Which HTTP status codes count as "ready": `200`, `2xx`, `200-299` or a comma list of those.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusSpec {
    ranges: Vec<(u16, u16)>,
}

impl StatusSpec {
    pub fn parse(input: &str) -> Result<Self, String> {
        let ranges = input
            .split(',')
            .map(|part| parse_part(part.trim()))
            .collect::<Result<Vec<_>, _>>()?;
        if ranges.is_empty() {
            return Err(input.to_string());
        }
        Ok(Self { ranges })
    }

    pub fn accepts(&self, code: u16) -> bool {
        self.ranges
            .iter()
            .any(|(low, high)| (*low..=*high).contains(&code))
    }
}

fn parse_part(part: &str) -> Result<(u16, u16), String> {
    let fail = || part.to_string();
    if let Some(class) = part.strip_suffix("xx") {
        let digit: u16 = class.parse().map_err(|_| fail())?;
        return if (1..=5).contains(&digit) {
            Ok((digit * 100, digit * 100 + 99))
        } else {
            Err(fail())
        };
    }
    if let Some((low, high)) = part.split_once('-') {
        let (low, high) = (code(low).ok_or_else(fail)?, code(high).ok_or_else(fail)?);
        return if low <= high {
            Ok((low, high))
        } else {
            Err(fail())
        };
    }
    let single = code(part).ok_or_else(fail)?;
    Ok((single, single))
}

fn code(text: &str) -> Option<u16> {
    text.trim()
        .parse()
        .ok()
        .filter(|value| (100..=599).contains(value))
}

#[cfg(test)]
mod tests {
    use super::StatusSpec;

    #[test]
    fn single_code() {
        let spec = StatusSpec::parse("204").unwrap();
        assert!(spec.accepts(204));
        assert!(!spec.accepts(200));
    }

    #[test]
    fn class_range_and_list() {
        let spec = StatusSpec::parse("2xx, 404, 500-502").unwrap();
        assert!([200, 299, 404, 500, 502].iter().all(|c| spec.accepts(*c)));
        assert!(![199, 300, 403, 503].iter().any(|c| spec.accepts(*c)));
    }

    #[test]
    fn default_range_accepts_redirects() {
        let spec = StatusSpec::parse("200-399").unwrap();
        assert!(spec.accepts(200) && spec.accepts(301) && !spec.accepts(404) && !spec.accepts(199));
    }

    #[test]
    fn rejects_garbage() {
        for bad in ["", "abc", "9xx", "600", "99", "300-200", "2xx,,"] {
            assert!(StatusSpec::parse(bad).is_err(), "{bad} should be rejected");
        }
    }
}
