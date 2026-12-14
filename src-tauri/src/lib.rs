use serde_json::Value;

const API_BASE: &str = "https://docmathdz.dev/api/mobile/v1";

async fn get_json(path: &str) -> Result<Value, String> {
    let url = format!("{API_BASE}{path}");
    let client = reqwest::Client::builder()
        .user_agent("DocMathDZ-Android/0.1")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.json::<Value>().await.map_err(|e| e.to_string())
}

fn enc(s: &str) -> String {
    // ترميز بسيط لقيم الاستعلام
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// بيانات الشاشة الرئيسية: إحصاءات وأحدث المواضيع والإعلانات
#[tauri::command]
async fn fetch_home() -> Result<Value, String> {
    get_json("/home").await
}

/// قائمة المواضيع من واجهة الموبايل العامة مع بحث وفلاتر
#[tauri::command]
async fn fetch_topics(
    query: Option<String>,
    year: Option<i64>,
    university: Option<String>,
    specialty: Option<String>,
    page: Option<i64>,
) -> Result<Value, String> {
    let mut qs: Vec<String> = vec!["limit=30".into()];
    if let Some(q) = query.filter(|q| !q.trim().is_empty()) {
        qs.push(format!("q={}", enc(q.trim())));
    }
    if let Some(y) = year {
        qs.push(format!("year={y}"));
    }
    if let Some(u) = university.filter(|u| !u.is_empty()) {
        qs.push(format!("university={}", enc(&u)));
    }
    if let Some(s) = specialty.filter(|s| !s.is_empty()) {
        qs.push(format!("specialty={}", enc(&s)));
    }
    if let Some(p) = page {
        qs.push(format!("page={p}"));
    }
    get_json(&format!("/topics?{}", qs.join("&"))).await
}

/// تفاصيل موضوع واحد مع تمارينه وحلولها
#[tauri::command]
async fn fetch_topic(slug: String) -> Result<Value, String> {
    get_json(&format!("/topics/{}", enc(&slug))).await
}

#[tauri::command]
async fn fetch_universities() -> Result<Value, String> {
    get_json("/universities").await
}

#[tauri::command]
async fn fetch_announcements() -> Result<Value, String> {
    get_json("/announcements?limit=30").await
}

#[tauri::command]
fn app_info() -> Value {
    serde_json::json!({
        "name": "DocMath DZ",
        "version": env!("CARGO_PKG_VERSION"),
        "apiBase": API_BASE,
        "engine": "Tauri 2 + Rust"
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            fetch_home,
            fetch_topics,
            fetch_topic,
            fetch_universities,
            fetch_announcements,
            app_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running DocMath DZ");
}
