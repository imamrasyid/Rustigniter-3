//! Port of `application/config/smileys.php`.

use std::collections::HashMap;

pub fn smileys() -> HashMap<String, (String, String, String, String)> {
    let mut map = HashMap::new();
    map.insert(
        ":-)".into(),
        ("smile.gif".into(), "19".into(), "19".into(), "smile".into()),
    );
    map.insert(
        ":)".into(),
        ("smile.gif".into(), "19".into(), "19".into(), "smile".into()),
    );
    map.insert(
        ";-)".into(),
        ("wink.gif".into(), "19".into(), "19".into(), "wink".into()),
    );
    map.insert(
        ":-D".into(),
        (
            "bigsmile.gif".into(),
            "19".into(),
            "19".into(),
            "big smile".into(),
        ),
    );
    map.insert(
        ":-(".into(),
        ("sad.gif".into(), "19".into(), "19".into(), "sad".into()),
    );
    map
}
