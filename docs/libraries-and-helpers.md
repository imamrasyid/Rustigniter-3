# Libraries & Helpers Reference

## System Libraries (`src/system/libraries/`)

### Session (`CiSession`)
Supports cookie-backed sessions, `flashdata` (single-request flash messages), and session ID regeneration:

```rust
use codeigniter_rs::system::CiSession;

let mut session = CiSession::new("ci_session");
session.set_userdata("user_id", "42");
session.set_flashdata("notice", "Saved!");
```

### Cache (`CiCache` & `CiFileCache`)
In-memory and file-based key-value caching with TTL expiration.

### Form Validation (`CiValidation`)
Rule-based validation supporting `required`, `min_length`, `max_length`, `exact_length`, `valid_email`, `numeric`, `integer`, `alpha`, `alpha_numeric`, and custom error messages.

### Encryption (`CiEncryption` & `CiEncrypt`)
Authenticated encryption using **AES-GCM**.

### Other Ported Libraries
`CiEmail`, `CiUpload`, `CiPagination`, `CiParser`, `CiTable`, `CiCalendar`, `CiCart`, `CiMigration`, `CiProfiler`, `CiUnitTest`, `CiUserAgent`, `CiTypography`, `CiJavascript`, `CiFtp`, `CiImageLib`, `CiTrackback`, `CiXmlRpc`, `CiXmlRpcs`, `CiZip`.

## System Helpers (`src/system/helpers/`)

Helpers can be called directly via their Rust structs or registered in `CiHelpers`:

- **URL & Form**: `url_helper` (`site_url`, `base_url`, `anchor`), `form_helper` (`form_open`, `form_input`, `form_close`)
- **Text & String**: `text_helper` (`CiText`), `string_helper` (`CiString`), `inflector_helper` (`CiInflector`), `typography_helper` (`CiTypographyHelper`)
- **HTML & XML**: `html_helper` (`CiHtml`), `xml_helper` (`CiXml`), `smiley_helper` (`CiSmiley`)
- **Data & Numbers**: `array_helper` (`CiArray`), `number_helper` (`CiNumber`), `date_helper` (`CiDate`)
- **Files & Paths**: `file_helper` (`CiFile`), `directory_helper` (`CiDirectory`), `path_helper` (`CiPath`)
- **Security & Web**: `security_helper` (`CiSecurityHelper`), `cookie_helper` (`CiCookie`), `language_helper` (`CiLanguageHelper`), `captcha_helper` (`CiCaptcha`)
