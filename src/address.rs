use crate::geo_data::{DISTRICTS, DIVISIONS, UNIONS, UPAZILAS};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors for address operations.
#[derive(Debug, Error)]
pub enum AddressError {
    #[error("Division not found: {0}")]
    DivisionNotFound(String),
    #[error("District not found: {0}")]
    DistrictNotFound(String),
    #[error("Upazila not found: {0}")]
    UpazilaNotFound(String),
}

// ─────────────────────────────────────────────
//  Address structs
// ─────────────────────────────────────────────

/// A complete Bangladeshi postal address mapped for JSON serialization.
///
/// This struct aligns with the standard GeoCode-based JSON format:
/// ```json
/// {
///   "division": { "geoCode": "3", "name": "ঢাকা" },
///   "district": { "geoCode": "10", "name": "ঢাকা" },
///   "upazila": { "geoCode": "06", "name": "মিরপুর" }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanglaAddress {
    /// Division (বিভাগ)
    pub division: AddressComponent,
    /// District (জেলা)
    pub district: AddressComponent,
    /// Upazila / Thana (উপজেলা / থানা)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upazila: Option<AddressComponent>,
    /// Union / Ward (ইউনিয়ন / ওয়ার্ড)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub union: Option<AddressComponent>,
    /// Village / Area / Road (গ্রাম / এলাকা / রোড)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    /// House/Flat number or identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub house: Option<String>,
    /// Postal code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
}

/// A name + geo-code pair for an administrative level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddressComponent {
    #[serde(rename = "geoCode")]
    pub geo_code: String,
    pub name: String,
}

impl BanglaAddress {
    /// Construct a new `BanglaAddress` using geo-codes for division and district.
    ///
    /// The builder automatically looks up the Bengali name for valid codes.
    /// If an unknown code is provided, it safely falls back to using the query string
    /// as both the `geoCode` and `name`.
    ///
    /// # Examples
    /// ```rust
    /// use bangla::address::BanglaAddress;
    ///
    /// // Code "3" is Dhaka Division, Code "10" is Dhaka District
    /// let addr = BanglaAddress::new("3", "10");
    /// assert_eq!(addr.division.name, "ঢাকা");
    /// assert_eq!(addr.district.name, "ঢাকা");
    /// ```
    pub fn new(division_code: &str, district_code: &str) -> Self {
        let division = DIVISIONS
            .iter()
            .find(|(code, _)| *code == division_code)
            .map(|(code, name)| AddressComponent {
                geo_code: code.to_string(),
                name: name.to_string(),
            })
            .unwrap_or_else(|| AddressComponent {
                geo_code: division_code.to_string(),
                name: division_code.to_string(),
            });

        let district = DISTRICTS
            .iter()
            .find(|(div, dc, _)| *div == division_code && *dc == district_code)
            .map(|(_, dc, bn)| AddressComponent {
                geo_code: dc.to_string(),
                name: bn.to_string(),
            })
            .unwrap_or_else(|| AddressComponent {
                geo_code: district_code.to_string(),
                name: district_code.to_string(),
            });

        Self {
            division,
            district,
            upazila: None,
            union: None,
            area: None,
            house: None,
            postal_code: None,
        }
    }

    /// Set the upazila by name or geo code.
    ///
    /// Automatically looks up the provided query against the internal upazila database for the
    /// currently set district. If a match is found, it populates both the geo-code and the exact name.
    ///
    /// # Examples
    /// ```rust
    /// use bangla::address::BanglaAddress;
    ///
    /// let addr = BanglaAddress::new("3", "10").with_upazila("মিরপুর");
    /// assert_eq!(addr.upazila.as_ref().unwrap().geo_code, "01");
    /// ```
    pub fn with_upazila(mut self, query: impl Into<String>) -> Self {
        let q = query.into();
        let district_code = &self.district.geo_code;

        let found = UPAZILAS
            .iter()
            .find(|(dist, code, name)| dist == district_code && (*code == q || *name == q));

        if let Some((_, code, name)) = found {
            self.upazila = Some(AddressComponent {
                geo_code: code.to_string(),
                name: name.to_string(),
            });
        } else {
            // Fallback
            self.upazila = Some(AddressComponent {
                geo_code: q.clone(),
                name: q,
            });
        }
        self
    }

    /// Set the union by name or geo code.
    ///
    /// Automatically looks up the provided query against the internal union database for the
    /// currently set upazila.
    ///
    /// # Examples
    /// ```rust
    /// use bangla::address::BanglaAddress;
    ///
    /// let addr = BanglaAddress::new("3", "10")
    ///     .with_upazila("মিরপুর")
    ///     .with_union("পল্লবী");
    /// assert_eq!(addr.union.as_ref().unwrap().name, "পল্লবী");
    /// ```
    pub fn with_union(mut self, query: impl Into<String>) -> Self {
        let q = query.into();

        if let Some(upz) = &self.upazila {
            let upz_code = &upz.geo_code;
            let found = UNIONS
                .iter()
                .find(|(u_code, code, name)| u_code == upz_code && (*code == q || *name == q));

            if let Some((_, code, name)) = found {
                self.union = Some(AddressComponent {
                    geo_code: code.to_string(),
                    name: name.to_string(),
                });
                return self;
            }
        }

        // Fallback if upazila is not set or not found
        self.union = Some(AddressComponent {
            geo_code: q.clone(),
            name: q,
        });

        self
    }

    /// Set the local area, village, or road.
    pub fn with_area(mut self, area: impl Into<String>) -> Self {
        self.area = Some(area.into());
        self
    }

    /// Set the house number or apartment details.
    pub fn with_house(mut self, house: impl Into<String>) -> Self {
        self.house = Some(house.into());
        self
    }

    /// Set the postal code.
    pub fn with_postal_code(mut self, code: impl Into<String>) -> Self {
        self.postal_code = Some(code.into());
        self
    }

    /// Serializes this address to a JSON string.
    ///
    /// # Examples
    /// ```rust
    /// use bangla::address::BanglaAddress;
    ///
    /// let addr = BanglaAddress::new("3", "10").with_postal_code("১২১৬");
    /// let json = addr.to_json();
    /// assert!(json.contains("\"geoCode\": \"3\""));
    /// assert!(json.contains("১২১৬"));
    /// ```
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Formats as a single-line postal address in Bengali.
    ///
    /// Order: House, Area, Union, Upazila, District, Division, Postal Code, Bangladesh
    ///
    /// # Examples
    /// ```rust
    /// use bangla::address::BanglaAddress;
    ///
    /// let addr = BanglaAddress::new("3", "10").with_upazila("মিরপুর");
    /// assert_eq!(addr.format(), "মিরপুর, ঢাকা, ঢাকা, বাংলাদেশ");
    /// ```
    pub fn format(&self) -> String {
        let mut parts = Vec::new();
        if let Some(ref h) = self.house {
            parts.push(h.clone());
        }
        if let Some(ref a) = self.area {
            parts.push(a.clone());
        }
        if let Some(ref u) = self.union {
            parts.push(u.name.clone());
        }
        if let Some(ref upz) = self.upazila {
            parts.push(upz.name.clone());
        }
        parts.push(self.district.name.clone());
        parts.push(self.division.name.clone());
        if let Some(ref p) = self.postal_code {
            parts.push(p.clone());
        }
        parts.push("বাংলাদেশ".to_string());
        parts.join(", ")
    }
}

// ─────────────────────────────────────────────
//  Lookup helpers
// ─────────────────────────────────────────────

/// Find a division by geo-code or Bengali name.
///
/// # Examples
/// ```rust
/// use bangla::address::find_division;
///
/// let div = find_division("ঢাকা").unwrap();
/// assert_eq!(div.geo_code, "3");
/// ```
pub fn find_division(query: &str) -> Option<AddressComponent> {
    DIVISIONS
        .iter()
        .find(|(code, name)| *code == query || *name == query)
        .map(|(code, name)| AddressComponent {
            geo_code: code.to_string(),
            name: name.to_string(),
        })
}

/// Returns all districts belonging to a division geo-code.
///
/// # Examples
/// ```rust
/// use bangla::address::districts_in_division;
///
/// // Get all districts in Dhaka Division (Code "3")
/// let dists = districts_in_division("3");
/// assert!(dists.iter().any(|d| d.name == "গাজীপুর"));
/// ```
pub fn districts_in_division(division_code: &str) -> Vec<AddressComponent> {
    DISTRICTS
        .iter()
        .filter(|(div, _, _)| *div == division_code)
        .map(|(_, dc, bn)| AddressComponent {
            geo_code: dc.to_string(),
            name: bn.to_string(),
        })
        .collect()
}

/// Find a district by its geo-code or name.
///
/// # Examples
/// ```rust
/// use bangla::address::find_district;
///
/// let dist = find_district("নরসিংদী").unwrap();
/// assert_eq!(dist.geo_code, "08");
/// ```
pub fn find_district(query: &str) -> Option<AddressComponent> {
    DISTRICTS
        .iter()
        .find(|(_, dc, bn)| *dc == query || *bn == query)
        .map(|(_, dc, bn)| AddressComponent {
            geo_code: dc.to_string(),
            name: bn.to_string(),
        })
}

/// Returns all upazilas belonging to a district geo-code.
///
/// # Examples
/// ```rust
/// use bangla::address::upazilas_in_district;
///
/// let upz = upazilas_in_district("10"); // Dhaka District
/// assert!(!upz.is_empty());
/// ```
pub fn upazilas_in_district(district_code: &str) -> Vec<AddressComponent> {
    UPAZILAS
        .iter()
        .filter(|(dist, _, _)| *dist == district_code)
        .map(|(_, code, name)| AddressComponent {
            geo_code: code.to_string(),
            name: name.to_string(),
        })
        .collect()
}

/// Returns all unions belonging to an upazila geo-code.
///
/// # Examples
/// ```rust
/// use bangla::address::unions_in_upazila;
///
/// let unions = unions_in_upazila("06"); // Mirpur Upazila
/// assert!(!unions.is_empty());
/// ```
pub fn unions_in_upazila(upazila_code: &str) -> Vec<AddressComponent> {
    UNIONS
        .iter()
        .filter(|(upz, _, _)| *upz == upazila_code)
        .map(|(_, code, name)| AddressComponent {
            geo_code: code.to_string(),
            name: name.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_address_builder() {
        let addr = BanglaAddress::new("3", "10")
            .with_upazila("মিরপুর")
            .with_union("পল্লবী")
            .with_area("সেকশন-১১")
            .with_postal_code("১২১৬");

        assert_eq!(addr.division.name, "ঢাকা");
        assert_eq!(addr.district.name, "ঢাকা");
        assert_eq!(addr.upazila.as_ref().unwrap().name, "মিরপুর");
        assert_eq!(addr.postal_code.as_deref(), Some("১২১৬"));
    }

    #[test]
    fn test_format() {
        let addr = BanglaAddress::new("3", "10")
            .with_upazila("মিরপুর")
            .with_union("পল্লবী");
        let s = addr.format();
        assert!(s.contains("ঢাকা"));
        assert!(s.contains("বাংলাদেশ"));
    }

    #[test]
    fn test_json_output() {
        let addr = BanglaAddress::new("3", "10")
            .with_upazila("মিরপুর")
            .with_postal_code("1216");
        let json = addr.to_json();
        assert!(json.contains("\"geoCode\""));
        assert!(json.contains("1216"));
    }

    #[test]
    fn test_find_division() {
        let d = find_division("ঢাকা").unwrap();
        assert_eq!(d.geo_code, "3");
        let d2 = find_division("3").unwrap();
        assert_eq!(d2.geo_code, "3");
    }

    #[test]
    fn test_districts_in_division() {
        let dists = districts_in_division("3");
        assert!(dists.iter().any(|d| d.name == "ঢাকা"));
        assert!(dists.iter().any(|d| d.name == "গাজীপুর"));
    }

    #[test]
    fn test_find_district() {
        let d = find_district("নরসিংদী").unwrap();
        assert_eq!(d.geo_code, "08");
    }
}
