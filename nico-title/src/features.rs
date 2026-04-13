use std::collections::HashMap;

/// 文字の種類を分類
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CharType {
    Kanji,
    Hiragana,
    Katakana,
    AsciiLetter,
    AsciiDigit,
    AsciiSymbol,
    FullwidthSymbol,
    Space,
    Other,
}

impl CharType {
    pub fn of(c: char) -> Self {
        match c {
            '\u{4E00}'..='\u{9FFF}' => CharType::Kanji,
            '\u{3040}'..='\u{309F}' => CharType::Hiragana,
            '\u{30A0}'..='\u{30FF}' => CharType::Katakana,

            'A'..='Z' | 'a'..='z' => CharType::AsciiLetter,
            '0'..='9' => CharType::AsciiDigit,

            '!' | '@' | '#' | '$' | '%' | '&' | '*' | '-' | '_' | '=' | '+' | '{' | '}' | ';'
            | ':' | '\'' | '"' | '<' | '>' | '\\' | '|' | '`' | '^' | '(' | ')' | '[' | ']'
            | ',' | '.' | '/' | '?' | '~' => CharType::AsciiSymbol,

            '\u{FF01}'..='\u{FF0F}'
            | '\u{FF1A}'..='\u{FF20}'
            | '\u{FF3B}'..='\u{FF40}'
            | '\u{FF5B}'..='\u{FF65}' => CharType::FullwidthSymbol,

            ' ' | '\t' | '\u{3000}' => CharType::Space,

            _ => CharType::Other,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            CharType::Kanji => "kanji",
            CharType::Hiragana => "hiragana",
            CharType::Katakana => "katakana",
            CharType::AsciiLetter => "ascii_letter",
            CharType::AsciiDigit => "ascii_digit",
            CharType::AsciiSymbol => "ascii_symbol",
            CharType::FullwidthSymbol => "fullwidth_symbol",
            CharType::Space => "space",
            CharType::Other => "other",
        }
    }
}

pub struct FeatureExtractor {
    /// 特徴量文字列 → ID
    pub feature_map: HashMap<String, usize>,
}

impl FeatureExtractor {
    pub fn new() -> Self {
        Self {
            feature_map: HashMap::new(),
        }
    }

    fn get_feature_id(&mut self, feature: String) -> usize {
        let len = self.feature_map.len();
        *self.feature_map.entry(feature).or_insert(len)
    }

    fn add(&mut self, out: &mut Vec<usize>, feat: impl Into<String>) {
        out.push(self.get_feature_id(feat.into()));
    }

    fn char_at(chars: &[char], idx: isize) -> Option<char> {
        if idx < 0 || idx as usize >= chars.len() {
            None
        } else {
            Some(chars[idx as usize])
        }
    }

    fn substring(chars: &[char], start: isize, end: isize) -> Option<String> {
        if start < 0 || end < start {
            return None;
        }
        let s = start as usize;
        let e = end as usize;
        if e > chars.len() {
            return None;
        }
        Some(chars[s..e].iter().collect())
    }

    fn normalize_title(title: &str) -> String {
        title.to_lowercase()
    }

    fn char_pos_to_byte_pos(title: &str, char_idx: usize) -> usize {
        title
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(title.len())
    }

    fn is_open_bracket(c: char) -> bool {
        matches!(c, '【' | '(' | '（' | '[' | '［' | '「' | '『' | '<' | '＜')
    }

    fn is_close_bracket(c: char) -> bool {
        matches!(c, '】' | ')' | '）' | ']' | '］' | '」' | '』' | '>' | '＞')
    }

    fn is_separator(c: char) -> bool {
        matches!(
            c,
            '/' | '／' | '-' | '–' | '—' | '｜' | '|' | '_' | ':' | '：'
        )
    }

    fn bracket_depths(chars: &[char]) -> Vec<usize> {
        let mut depths = vec![0; chars.len()];
        let mut depth = 0usize;
        for (i, &c) in chars.iter().enumerate() {
            if Self::is_close_bracket(c) && depth > 0 {
                depth -= 1;
            }
            depths[i] = depth;
            if Self::is_open_bracket(c) {
                depth += 1;
            }
        }
        depths
    }

    fn all_occurrences(haystack: &str, needle: &str) -> Vec<usize> {
        if needle.is_empty() {
            return vec![];
        }
        let mut out = Vec::new();
        let mut start_byte = 0usize;
        while let Some(pos) = haystack[start_byte..].find(needle) {
            let byte_pos = start_byte + pos;
            let char_pos = haystack[..byte_pos].chars().count();
            out.push(char_pos);
            start_byte = byte_pos + needle.len();
        }
        out
    }

    fn nearest_distance(idx: usize, positions: &[usize]) -> Option<usize> {
        positions.iter().map(|&p| idx.abs_diff(p)).min()
    }

    pub fn extract_features(&mut self, title: &str, idx: usize) -> Vec<usize> {
        let chars: Vec<char> = title.chars().collect();
        if idx >= chars.len() {
            return vec![];
        }

        let mut features = Vec::new();
        let curr = chars[idx];
        let curr_type = CharType::of(curr);
        let prev = Self::char_at(&chars, idx as isize - 1);
        let next = Self::char_at(&chars, idx as isize + 1);
        let prev2 = Self::char_at(&chars, idx as isize - 2);
        let next2 = Self::char_at(&chars, idx as isize + 2);

        let title_len = chars.len();
        let depths = Self::bracket_depths(&chars);

        // --- 基本 ---
        self.add(&mut features, format!("char_type:{}", curr_type.name()));
        self.add(&mut features, format!("curr_char:{}", curr));
        self.add(
            &mut features,
            format!(
                "prev_char:{}",
                prev.map(|c| c.to_string())
                    .unwrap_or_else(|| "<BOS>".into())
            ),
        );
        self.add(
            &mut features,
            format!(
                "next_char:{}",
                next.map(|c| c.to_string())
                    .unwrap_or_else(|| "<EOS>".into())
            ),
        );

        if let Some(p) = prev {
            self.add(
                &mut features,
                format!("prev_type:{}", CharType::of(p).name()),
            );
        } else {
            self.add(&mut features, "is_start");
        }

        if let Some(n) = next {
            self.add(
                &mut features,
                format!("next_type:{}", CharType::of(n).name()),
            );
        } else {
            self.add(&mut features, "is_end");
        }

        // --- n-gram / 周辺文脈 ---
        if let Some(bg) = Self::substring(&chars, idx as isize, idx as isize + 2) {
            self.add(&mut features, format!("char_bigram_r:{}", bg));
        }
        if let Some(bg) = Self::substring(&chars, idx as isize - 1, idx as isize + 1) {
            self.add(&mut features, format!("char_bigram_l:{}", bg));
        }
        if let Some(tg) = Self::substring(&chars, idx as isize - 1, idx as isize + 2) {
            self.add(&mut features, format!("char_trigram:{}", tg));
        }

        // 文字種の連接
        let prev_type = prev.map(CharType::of);
        let next_type = next.map(CharType::of);
        if let Some(pt) = prev_type {
            self.add(
                &mut features,
                format!("prev_curr_type:{}+{}", pt.name(), curr_type.name()),
            );
        }
        if let Some(nt) = next_type {
            self.add(
                &mut features,
                format!("curr_next_type:{}+{}", curr_type.name(), nt.name()),
            );
        }

        // --- 位置 ---
        if idx < 3 {
            self.add(&mut features, "pos:start3");
        }
        if idx + 3 >= title_len {
            self.add(&mut features, "pos:end3");
        }
        if idx < 5 {
            self.add(&mut features, "pos:start5");
        }
        if idx + 5 >= title_len {
            self.add(&mut features, "pos:end5");
        }

        let pos_bucket = idx * 5 / title_len.max(1);
        self.add(&mut features, format!("pos_bucket:{}", pos_bucket));

        // --- 括弧内外 ---
        let depth = depths[idx];
        self.add(&mut features, format!("bracket_depth:{}", depth.min(3)));
        if depth > 0 {
            self.add(&mut features, "inside_bracket");
        } else {
            self.add(&mut features, "outside_bracket");
        }

        if Self::is_open_bracket(curr) {
            self.add(&mut features, "curr_is_open_bracket");
        }
        if Self::is_close_bracket(curr) {
            self.add(&mut features, "curr_is_close_bracket");
        }

        // 括弧境界近傍
        if prev.map(Self::is_open_bracket).unwrap_or(false) {
            self.add(&mut features, "after_open_bracket");
        }
        if next.map(Self::is_close_bracket).unwrap_or(false) {
            self.add(&mut features, "before_close_bracket");
        }

        // --- セパレータそのもの / 前後 ---
        if Self::is_separator(curr) {
            self.add(&mut features, "curr_is_separator");
        }
        if prev.map(Self::is_separator).unwrap_or(false) {
            self.add(&mut features, "after_separator");
        }
        if next.map(Self::is_separator).unwrap_or(false) {
            self.add(&mut features, "before_separator");
        }

        // 区切りに挟まれているか
        if prev.map(Self::is_separator).unwrap_or(false)
            && next.map(Self::is_separator).unwrap_or(false)
        {
            self.add(&mut features, "between_separators");
        }

        // --- 単語っぽさ / 連続列の属性 ---
        let same_as_prev_type = prev.map(|c| CharType::of(c) == curr_type).unwrap_or(false);
        let same_as_next_type = next.map(|c| CharType::of(c) == curr_type).unwrap_or(false);
        if same_as_prev_type {
            self.add(&mut features, "same_type_as_prev");
        }
        if same_as_next_type {
            self.add(&mut features, "same_type_as_next");
        }
        if same_as_prev_type && same_as_next_type {
            self.add(&mut features, "inside_same_type_run");
        }

        // 句読点・終端記号っぽさ
        if matches!(curr, '。' | '、' | '!' | '！' | '?' | '？' | '.') {
            self.add(&mut features, "curr_is_punct");
        }
        if next
            .map(|c| matches!(c, '。' | '、' | '!' | '！' | '?' | '？' | '.'))
            .unwrap_or(false)
        {
            self.add(&mut features, "before_punct");
        }

        // --- キーワード近傍 ---
        let normalized = Self::normalize_title(title);
        let keywords = [
            "feat",
            "feat.",
            "ft.",
            "with",
            "mv",
            "official",
            "music video",
            "オリジナル曲",
            "クロスフェード",
            "short ver",
            "full ver",
            "初音ミク",
            "重音テト",
            "鏡音",
            "可不",
            "知声",
            "flower",
            "歌ってみた",
            "cover",
        ];

        for kw in keywords {
            let positions = Self::all_occurrences(&normalized, kw);
            if positions.is_empty() {
                continue;
            }
            if let Some(d) = Self::nearest_distance(idx, &positions)
                && d <= 8
            {
                self.add(
                    &mut features,
                    format!("near_kw:{}:{}", kw.replace(' ', "_"), d),
                );
            }
            for &p in &positions {
                let kw_len = kw.chars().count();
                if idx >= p && idx < p + kw_len {
                    self.add(&mut features, format!("inside_kw:{}", kw.replace(' ', "_")));
                }
                if idx + 1 == p {
                    self.add(
                        &mut features,
                        format!("just_before_kw:{}", kw.replace(' ', "_")),
                    );
                }
                if idx == p + kw_len {
                    self.add(
                        &mut features,
                        format!("just_after_kw:{}", kw.replace(' ', "_")),
                    );
                }
            }
        }

        // --- 全セパレータの距離 ---
        let separator_strings = ["/", "／", "【", "】", "(", ")", "-", "｜", "|", "_", ":"];
        for sep in separator_strings {
            let positions = Self::all_occurrences(title, sep);
            if positions.is_empty() {
                continue;
            }
            if let Some(d) = Self::nearest_distance(idx, &positions)
                && d <= 6
            {
                self.add(&mut features, format!("sep_dist:{}:{}", sep, d));
            }
        }

        // --- 局所パターン ---
        // 英字列 + separator の直前/直後など
        if curr_type == CharType::AsciiLetter && next.map(Self::is_separator).unwrap_or(false) {
            self.add(&mut features, "ascii_before_separator");
        }
        if prev.map(Self::is_separator).unwrap_or(false) && curr_type == CharType::AsciiLetter {
            self.add(&mut features, "ascii_after_separator");
        }
        if curr_type == CharType::Katakana && next.map(Self::is_separator).unwrap_or(false) {
            self.add(&mut features, "katakana_before_separator");
        }
        if curr_type == CharType::Kanji && next.map(Self::is_separator).unwrap_or(false) {
            self.add(&mut features, "kanji_before_separator");
        }

        // --- 直近コンテキスト文字列 ---
        // 例: feat の直前/直後や "(...)" の中身っぽさを拾う
        let byte_idx = Self::char_pos_to_byte_pos(title, idx);
        let prefix = &title[..byte_idx];
        let suffix = &title[byte_idx..];

        if prefix.ends_with("feat.") || prefix.ends_with("feat") || prefix.ends_with("ft.") {
            self.add(&mut features, "after_feat_marker");
        }
        if suffix.starts_with("feat.") || suffix.starts_with("feat") || suffix.starts_with("ft.") {
            self.add(&mut features, "before_feat_marker");
        }

        // 2文字離れた情報も少しだけ
        if let Some(c) = prev2 {
            self.add(
                &mut features,
                format!("prev2_type:{}", CharType::of(c).name()),
            );
        }
        if let Some(c) = next2 {
            self.add(
                &mut features,
                format!("next2_type:{}", CharType::of(c).name()),
            );
        }

        features
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_type() {
        assert_eq!(CharType::of('曲'), CharType::Kanji);
        assert_eq!(CharType::of('ぎ'), CharType::Hiragana);
        assert_eq!(CharType::of('ミ'), CharType::Katakana);
        assert_eq!(CharType::of('a'), CharType::AsciiLetter);
        assert_eq!(CharType::of('5'), CharType::AsciiDigit);
    }

    #[test]
    fn test_extract_basic() {
        let mut ext = FeatureExtractor::new();
        let feats = ext.extract_features("曲名 / ボカロ", 0);
        assert!(!feats.is_empty());
        assert!(ext.feature_map.contains_key("is_start"));
    }

    #[test]
    fn test_extract_separator_context() {
        let mut ext = FeatureExtractor::new();
        let _ = ext.extract_features("曲名 / ボカロ", 2); // 名
        assert!(ext.feature_map.keys().any(|k| k.starts_with("sep_dist:/")));
    }

    #[test]
    fn test_extract_keyword_context() {
        let mut ext = FeatureExtractor::new();
        let _ = ext.extract_features("アトロポス feat. 初音ミク", 3);
        assert!(ext.feature_map.keys().any(|k| k.contains("feat")));
    }

    #[test]
    fn test_inside_bracket_feature() {
        let mut ext = FeatureExtractor::new();
        let _ = ext.extract_features("【初音ミク】ごめんなさい", 2);
        assert!(ext.feature_map.contains_key("inside_bracket"));
    }
}
