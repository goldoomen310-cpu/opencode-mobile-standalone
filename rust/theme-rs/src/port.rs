//! Rust port of `theme.ts`: `isPresetId`, `getTheme`, `avatarColorFor`.
//! Preset token data mirrors `theme-presets.ts` (generated from it).
#![forbid(unsafe_code)]

use serde_json::Value;

const PRESET_IDS: [&str; 5] = ["porcelain", "linen", "signal", "hotline", "phosphor"];

/// Port of isPresetId (theme.ts:57).
pub fn is_preset_id(value: Value) -> Result<bool, String> {
    Ok(matches!(&value, Value::String(s) if PRESET_IDS.contains(&s.as_str())))
}

fn parse(light: &str, dark: &str) -> (Value, Value) {
    (
        serde_json::from_str(light).unwrap_or(Value::Null),
        serde_json::from_str(dark).unwrap_or(Value::Null),
    )
}

fn preset_pair(id: &str) -> (Value, Value) {
    match id {
        "porcelain" => parse(
            "{\"background\":\"#F8F8F8\",\"surface\":\"#F8F8F8\",\"surfaceRaised\":\"#FFFFFF\",\"surfaceInteractiveWeak\":\"#E8EEFF\",\"surfaceSuccess\":\"#E3F5EA\",\"surfaceCritical\":\"#FCECEC\",\"textStrong\":\"#171717\",\"textBase\":\"#6F6F6F\",\"textWeak\":\"#8F8F8F\",\"textWeaker\":\"#C7C7C7\",\"textInteractive\":\"#1456F7\",\"iconInvert\":\"#FFFFFF\",\"borderWeak\":\"#E5E5E5\",\"borderWeaker\":\"#F0F0F0\",\"iconBase\":\"#8F8F8F\",\"iconStrong\":\"#171717\",\"buttonPrimary\":\"#171717\",\"interactive\":\"#1456F7\",\"success\":\"#089B00\",\"warning\":\"#C78B05\",\"error\":\"#CB321C\",\"info\":\"#5A5A8A\",\"diffAdd\":\"#089B00\",\"diffDelete\":\"#CB321C\",\"markdownCodeBg\":\"#00000014\",\"markdownH2\":\"#171717\",\"markdownLinkText\":\"#171717\",\"markdownListMarker\":\"#6F6F6F\",\"buttonPrimaryText\":\"#FFFFFF\",\"syntax\":{\"comment\":\"#8F8F8F\",\"keyword\":\"#1456F7\",\"string\":\"#087466\",\"property\":\"#5A5A8A\",\"type\":\"#8A6508\",\"constant\":\"#D8119C\",\"variable\":\"#CB321C\",\"operator\":\"#3A7A82\",\"punctuation\":\"#171717\",\"number\":\"#D8119C\",\"function\":\"#0B8A0B\",\"attribute\":\"#852743\"}}",
            "{\"background\":\"#121212\",\"surface\":\"#121212\",\"surfaceRaised\":\"#1C1C1C\",\"surfaceInteractiveWeak\":\"#161C2E\",\"surfaceSuccess\":\"#12261A\",\"surfaceCritical\":\"#2A1414\",\"textStrong\":\"#EDEDED\",\"textBase\":\"#A0A0A0\",\"textWeak\":\"#707070\",\"textWeaker\":\"#505050\",\"textInteractive\":\"#C0D4FB\",\"iconInvert\":\"#121212\",\"borderWeak\":\"#282828\",\"borderWeaker\":\"#232323\",\"iconBase\":\"#7E7E7E\",\"iconStrong\":\"#EDEDED\",\"buttonPrimary\":\"#EDEDED\",\"interactive\":\"#8BA8FF\",\"success\":\"#4EC97A\",\"warning\":\"#E0B04A\",\"error\":\"#E85A5A\",\"info\":\"#B4A6E0\",\"diffAdd\":\"#7AE0A0\",\"diffDelete\":\"#E85A5A\",\"markdownCodeBg\":\"#FFFFFF14\",\"markdownH2\":\"#EDEDED\",\"markdownLinkText\":\"#EDEDED\",\"markdownListMarker\":\"#A0A0A0\",\"buttonPrimaryText\":\"#121212\",\"syntax\":{\"comment\":\"#707070\",\"keyword\":\"#8BA8FF\",\"string\":\"#4EC9B8\",\"property\":\"#C4B08A\",\"type\":\"#E0B04A\",\"constant\":\"#7AD4E0\",\"variable\":\"#E06C75\",\"operator\":\"#56B6C2\",\"punctuation\":\"#EDEDED\",\"number\":\"#7AD4E0\",\"function\":\"#3CEF3C\",\"attribute\":\"#F045F0\"}}",
        ),
        "linen" => parse(
            "{\"background\":\"#F6F2EA\",\"surface\":\"#F6F2EA\",\"surfaceRaised\":\"#FFFFFF\",\"surfaceInteractiveWeak\":\"#EEF0E4\",\"surfaceSuccess\":\"#E8F0E0\",\"surfaceCritical\":\"#F6E8E2\",\"textStrong\":\"#2A2418\",\"textBase\":\"#6A5E4A\",\"textWeak\":\"#8E826C\",\"textWeaker\":\"#C4B8A4\",\"textInteractive\":\"#5C6B3A\",\"iconInvert\":\"#FFFFFF\",\"borderWeak\":\"#E4DDD2\",\"borderWeaker\":\"#EEE8DE\",\"iconBase\":\"#8E826C\",\"iconStrong\":\"#2A2418\",\"buttonPrimary\":\"#2A2418\",\"interactive\":\"#5C6B3A\",\"success\":\"#3A6B32\",\"warning\":\"#8A6508\",\"error\":\"#B83A32\",\"info\":\"#4A5A48\",\"diffAdd\":\"#3A6B32\",\"diffDelete\":\"#B83A32\",\"markdownCodeBg\":\"#00000014\",\"markdownH2\":\"#2A2418\",\"markdownLinkText\":\"#2A2418\",\"markdownListMarker\":\"#6A5E4A\",\"buttonPrimaryText\":\"#FFFFFF\",\"syntax\":{\"comment\":\"#8E826C\",\"keyword\":\"#5C6B3A\",\"string\":\"#3A6B32\",\"property\":\"#6A5838\",\"type\":\"#8A6508\",\"constant\":\"#BA0F87\",\"variable\":\"#B83A32\",\"operator\":\"#6A5838\",\"punctuation\":\"#2A2418\",\"number\":\"#BA0F87\",\"function\":\"#0D0DA6\",\"attribute\":\"#0F65BA\"}}",
            "{\"background\":\"#12100C\",\"surface\":\"#12100C\",\"surfaceRaised\":\"#1C1914\",\"surfaceInteractiveWeak\":\"#1C2014\",\"surfaceSuccess\":\"#142014\",\"surfaceCritical\":\"#241414\",\"textStrong\":\"#F2E8D8\",\"textBase\":\"#B8A890\",\"textWeak\":\"#8A7A68\",\"textWeaker\":\"#5A4E42\",\"textInteractive\":\"#C4D08A\",\"iconInvert\":\"#12100C\",\"borderWeak\":\"#2C261E\",\"borderWeaker\":\"#221C16\",\"iconBase\":\"#8A7A68\",\"iconStrong\":\"#F2E8D8\",\"buttonPrimary\":\"#F2E8D8\",\"interactive\":\"#C4D08A\",\"success\":\"#7AB86A\",\"warning\":\"#E0B04A\",\"error\":\"#E06A5A\",\"info\":\"#A8B8A0\",\"diffAdd\":\"#8FD080\",\"diffDelete\":\"#E06A5A\",\"markdownCodeBg\":\"#FFFFFF14\",\"markdownH2\":\"#F2E8D8\",\"markdownLinkText\":\"#F2E8D8\",\"markdownListMarker\":\"#B8A890\",\"buttonPrimaryText\":\"#12100C\",\"syntax\":{\"comment\":\"#8A7A68\",\"keyword\":\"#C4D08A\",\"string\":\"#7AB86A\",\"property\":\"#C8B48A\",\"type\":\"#E0B04A\",\"constant\":\"#CA38EF\",\"variable\":\"#E06A5A\",\"operator\":\"#A8B8A0\",\"punctuation\":\"#F2E8D8\",\"number\":\"#CA38EF\",\"function\":\"#6B6BF3\",\"attribute\":\"#3893EF\"}}",
        ),
        "signal" => parse(
            "{\"background\":\"#FFFFFF\",\"surface\":\"#F2F2F2\",\"surfaceRaised\":\"#F2F2F2\",\"surfaceInteractiveWeak\":\"#DCE6FF\",\"surfaceSuccess\":\"#D8F5E0\",\"surfaceCritical\":\"#FFE0E0\",\"textStrong\":\"#000000\",\"textBase\":\"#2A2A2A\",\"textWeak\":\"#4A4A4A\",\"textWeaker\":\"#7A7A7A\",\"textInteractive\":\"#0B3DFF\",\"iconInvert\":\"#FFFFFF\",\"borderWeak\":\"#1A1A1A\",\"borderWeaker\":\"#B8B8B8\",\"iconBase\":\"#2A2A2A\",\"iconStrong\":\"#000000\",\"buttonPrimary\":\"#000000\",\"interactive\":\"#0B3DFF\",\"success\":\"#007A22\",\"warning\":\"#8A6200\",\"error\":\"#C40000\",\"info\":\"#0033AA\",\"diffAdd\":\"#007A22\",\"diffDelete\":\"#C40000\",\"markdownCodeBg\":\"#00000018\",\"markdownH2\":\"#000000\",\"markdownLinkText\":\"#000000\",\"markdownListMarker\":\"#2A2A2A\",\"buttonPrimaryText\":\"#FFFFFF\",\"syntax\":{\"comment\":\"#4A4A4A\",\"keyword\":\"#0B3DFF\",\"string\":\"#007A22\",\"property\":\"#0033AA\",\"type\":\"#8A6200\",\"constant\":\"#D81289\",\"variable\":\"#C40000\",\"operator\":\"#000000\",\"punctuation\":\"#000000\",\"number\":\"#D81289\",\"function\":\"#9C0D84\",\"attribute\":\"#0F77BC\"}}",
            "{\"background\":\"#000000\",\"surface\":\"#000000\",\"surfaceRaised\":\"#141414\",\"surfaceInteractiveWeak\":\"#0A1838\",\"surfaceSuccess\":\"#082014\",\"surfaceCritical\":\"#280808\",\"textStrong\":\"#FFFFFF\",\"textBase\":\"#E0E0E0\",\"textWeak\":\"#C0C0C0\",\"textWeaker\":\"#8A8A8A\",\"textInteractive\":\"#B8D4FF\",\"iconInvert\":\"#000000\",\"borderWeak\":\"#E8E8E8\",\"borderWeaker\":\"#5A5A5A\",\"iconBase\":\"#E0E0E0\",\"iconStrong\":\"#FFFFFF\",\"buttonPrimary\":\"#FFFFFF\",\"interactive\":\"#7EB0FF\",\"success\":\"#3DFF7A\",\"warning\":\"#FFD24A\",\"error\":\"#FF5A5A\",\"info\":\"#9EC4FF\",\"diffAdd\":\"#3DFF7A\",\"diffDelete\":\"#FF5A5A\",\"markdownCodeBg\":\"#FFFFFF1F\",\"markdownH2\":\"#FFFFFF\",\"markdownLinkText\":\"#FFFFFF\",\"markdownListMarker\":\"#E0E0E0\",\"buttonPrimaryText\":\"#000000\",\"syntax\":{\"comment\":\"#C0C0C0\",\"keyword\":\"#7EB0FF\",\"string\":\"#3DFF7A\",\"property\":\"#FF5A5A\",\"type\":\"#FFD24A\",\"constant\":\"#D776A7\",\"variable\":\"#FF5A5A\",\"operator\":\"#FFFFFF\",\"punctuation\":\"#FFFFFF\",\"number\":\"#D776A7\",\"function\":\"#F36DF3\",\"attribute\":\"#5BF2D4\"}}",
        ),
        "hotline" => parse(
            "{\"background\":\"#F5F4F5\",\"surface\":\"#F5F4F5\",\"surfaceRaised\":\"#FFFFFF\",\"surfaceInteractiveWeak\":\"#FAD0EA\",\"surfaceSuccess\":\"#D8F4E6\",\"surfaceCritical\":\"#F8E0E6\",\"textStrong\":\"#1C161A\",\"textBase\":\"#5A5458\",\"textWeak\":\"#8A8488\",\"textWeaker\":\"#B8B2B6\",\"textInteractive\":\"#C4006E\",\"iconInvert\":\"#FFFFFF\",\"borderWeak\":\"#E4E0E2\",\"borderWeaker\":\"#EEEAEC\",\"iconBase\":\"#8A8488\",\"iconStrong\":\"#1C161A\",\"buttonPrimary\":\"#FF1493\",\"interactive\":\"#FF1493\",\"success\":\"#008F4A\",\"warning\":\"#FF8A00\",\"error\":\"#E00050\",\"info\":\"#9B00FF\",\"diffAdd\":\"#008F4A\",\"diffDelete\":\"#E00050\",\"markdownCodeBg\":\"#FF14931F\",\"markdownH2\":\"#1C161A\",\"markdownLinkText\":\"#C4006E\",\"markdownListMarker\":\"#5A5458\",\"buttonPrimaryText\":\"#FFFFFF\",\"syntax\":{\"comment\":\"#B06090\",\"keyword\":\"#C4006E\",\"string\":\"#008A47\",\"property\":\"#9B00FF\",\"type\":\"#B26100\",\"constant\":\"#1A6EEC\",\"variable\":\"#E00050\",\"operator\":\"#9B00FF\",\"punctuation\":\"#1C161A\",\"number\":\"#1A6EEC\",\"function\":\"#E5007C\",\"attribute\":\"#1E81AB\"}}",
            "{\"background\":\"#141214\",\"surface\":\"#141214\",\"surfaceRaised\":\"#1E1C1E\",\"surfaceInteractiveWeak\":\"#3A1830\",\"surfaceSuccess\":\"#102018\",\"surfaceCritical\":\"#241018\",\"textStrong\":\"#F4EEF2\",\"textBase\":\"#C4B8C0\",\"textWeak\":\"#8A8088\",\"textWeaker\":\"#5A5458\",\"textInteractive\":\"#FF6AD4\",\"iconInvert\":\"#141214\",\"borderWeak\":\"#2C282C\",\"borderWeaker\":\"#222022\",\"iconBase\":\"#8A8088\",\"iconStrong\":\"#F4EEF2\",\"buttonPrimary\":\"#FF4EC4\",\"interactive\":\"#FF4EC4\",\"success\":\"#3DFF9A\",\"warning\":\"#FFC04A\",\"error\":\"#FF5A90\",\"info\":\"#D080FF\",\"diffAdd\":\"#3DFF9A\",\"diffDelete\":\"#FF5A90\",\"markdownCodeBg\":\"#FF4EC428\",\"markdownH2\":\"#F4EEF2\",\"markdownLinkText\":\"#FF6AD4\",\"markdownListMarker\":\"#C4B8C0\",\"buttonPrimaryText\":\"#141214\",\"syntax\":{\"comment\":\"#D060A8\",\"keyword\":\"#FF4EC4\",\"string\":\"#3DFF9A\",\"property\":\"#D080FF\",\"type\":\"#FFC04A\",\"constant\":\"#579CE1\",\"variable\":\"#FF5A90\",\"operator\":\"#D080FF\",\"punctuation\":\"#F4EEF2\",\"number\":\"#579CE1\",\"function\":\"#6C6CF3\",\"attribute\":\"#BEF048\"}}",
        ),
        "phosphor" => parse(
            "{\"background\":\"#F3F4F2\",\"surface\":\"#F3F4F2\",\"surfaceRaised\":\"#FFFFFF\",\"surfaceInteractiveWeak\":\"#D4F0CC\",\"surfaceSuccess\":\"#D8F0D4\",\"surfaceCritical\":\"#F4E0DC\",\"textStrong\":\"#141814\",\"textBase\":\"#4A5248\",\"textWeak\":\"#7A8278\",\"textWeaker\":\"#A8B0A4\",\"textInteractive\":\"#007020\",\"iconInvert\":\"#FFFFFF\",\"borderWeak\":\"#E0E2DE\",\"borderWeaker\":\"#EAECEA\",\"iconBase\":\"#7A8278\",\"iconStrong\":\"#141814\",\"buttonPrimary\":\"#008F2A\",\"interactive\":\"#008F2A\",\"success\":\"#008F2A\",\"warning\":\"#C48400\",\"error\":\"#C40020\",\"info\":\"#00A060\",\"diffAdd\":\"#008F2A\",\"diffDelete\":\"#C40020\",\"markdownCodeBg\":\"#008F2A1F\",\"markdownH2\":\"#141814\",\"markdownLinkText\":\"#007020\",\"markdownListMarker\":\"#4A5248\",\"buttonPrimaryText\":\"#FFFFFF\",\"syntax\":{\"comment\":\"#3A7A40\",\"keyword\":\"#007020\",\"string\":\"#008A29\",\"property\":\"#008651\",\"type\":\"#A06C00\",\"constant\":\"#0E6DAD\",\"variable\":\"#C40020\",\"operator\":\"#007020\",\"punctuation\":\"#141814\",\"number\":\"#0E6DAD\",\"function\":\"#0C0C92\",\"attribute\":\"#912A72\"}}",
            "{\"background\":\"#101210\",\"surface\":\"#101210\",\"surfaceRaised\":\"#181C18\",\"surfaceInteractiveWeak\":\"#142814\",\"surfaceSuccess\":\"#102010\",\"surfaceCritical\":\"#201010\",\"textStrong\":\"#E8EDE8\",\"textBase\":\"#A8B4A8\",\"textWeak\":\"#7A847A\",\"textWeaker\":\"#4A5248\",\"textInteractive\":\"#39FF14\",\"iconInvert\":\"#101210\",\"borderWeak\":\"#282C28\",\"borderWeaker\":\"#1C201C\",\"iconBase\":\"#7A847A\",\"iconStrong\":\"#E8EDE8\",\"buttonPrimary\":\"#39FF14\",\"interactive\":\"#39FF14\",\"success\":\"#39FF14\",\"warning\":\"#FFB000\",\"error\":\"#FF3A3A\",\"info\":\"#6AFFC0\",\"diffAdd\":\"#39FF14\",\"diffDelete\":\"#FF3A3A\",\"markdownCodeBg\":\"#39FF1428\",\"markdownH2\":\"#E8EDE8\",\"markdownLinkText\":\"#39FF14\",\"markdownListMarker\":\"#A8B4A8\",\"buttonPrimaryText\":\"#101210\",\"syntax\":{\"comment\":\"#2A8A28\",\"keyword\":\"#39FF14\",\"string\":\"#6AFFC0\",\"property\":\"#FF3A3A\",\"type\":\"#FFB000\",\"constant\":\"#C82EEE\",\"variable\":\"#FF3A3A\",\"operator\":\"#39FF14\",\"punctuation\":\"#E8EDE8\",\"number\":\"#C82EEE\",\"function\":\"#7CFF6B\",\"attribute\":\"#3F7EDD\"}}",
        ),
        _ => {
            let p = preset_pair("porcelain");
            (p.0, p.1)
        }
    }
}

/// Port of getTheme (theme.ts:61).
pub fn get_theme(is_dark: bool, preset_id: Option<String>) -> Result<Value, String> {
    let id = preset_id.as_deref().unwrap_or("porcelain");
    let (light, dark) = preset_pair(id);
    Ok(if is_dark { dark } else { light })
}

const AVATAR_COLORS: [&str; 8] = [
    "#2E4A7A", "#7A3B3B", "#3B3B6E", "#2E5A56", "#5A3B5E", "#6E5138", "#33526B", "#5E2E3A",
];

/// Port of avatarColorFor (theme.ts:78).
pub fn avatar_color_for(seed: String) -> Result<String, String> {
    let mut hash: i32 = 0;
    for unit in seed.encode_utf16() {
        hash = hash.wrapping_mul(31).wrapping_add(unit as i32);
    }
    let index = hash.unsigned_abs() as usize % AVATAR_COLORS.len();
    Ok(AVATAR_COLORS[index].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_and_avatars() {
        assert!(is_preset_id(serde_json::json!("porcelain")).unwrap());
        assert!(!is_preset_id(serde_json::json!("nope")).unwrap());
        let dark = get_theme(true, None).unwrap();
        assert!(dark["background"].as_str().is_some());
        assert_eq!(avatar_color_for(String::new()).unwrap(), "#2E4A7A");
    }
}
