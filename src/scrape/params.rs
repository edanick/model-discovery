pub fn extract_parameters(text: &str) -> Option<String> {
    let lower = text.to_lowercase();

    let patterns = [
        "300b", "280b", "270b", "260b", "253b", "250b", "240b", "230b", "220b", "210b",
        "200b", "190b", "180b", "170b", "160b", "150b", "140b", "130b", "120b", "110b",
        "100b", "90b", "85b", "80b", "75b", "70b", "65b", "60b", "55b", "50b", "45b",
        "40b", "35b", "34b", "33b", "32b", "31b", "30b", "29b", "28b", "27b", "26b",
        "25b", "24b", "23b", "22b", "21b", "20b", "19b", "18b", "17b", "16b", "15b",
        "14b", "13b", "12b", "11b", "10b", "9b", "8b", "7b", "6b", "5b", "4b", "3b",
        "2.7b", "2.5b", "2b", "1.5b", "1.1b", "1b",
        "900m", "800m", "700m", "600m", "500m", "450m", "400m", "350m", "300m", "250m",
        "200m", "150m", "125m", "100m", "75m", "50m", "25m",
        "2t", "1t",
    ];

    let mut sorted_patterns: Vec<&str> = patterns.iter().map(|s| *s).collect();
    sorted_patterns.sort_by(|a, b| b.len().cmp(&a.len()));

    for pattern in &sorted_patterns {
        if lower.contains(pattern) {
            let upper = pattern.to_uppercase();
            return Some(upper);
        }
    }

    None
}
