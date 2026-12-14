# DocMath DZ — Android (Rust / Tauri 2)

تطبيق أندرويد بنواة Rust وواجهة ويب عربية RTL، يعيد استعمال تصميم الموقع وKaTeX.

## لماذا Tauri 2؟
- **Tauri 2 (المختار):** نواة Rust أصلية + واجهة HTML/CSS/JS داخل WebView النظام. حجم صغير، إعادة استعمال تصميم الموقع وKaTeX مباشرة، ودعم رسمي لأندرويد.
- **Dioxus:** واجهة Rust خالصة، لكن دعم الموبايل أحدث وأقل نضجًا، وKaTeX/RTL يحتاج عملًا إضافيًا.
- **Rust أندرويد خام (NDK):** تحكم كامل لكن بناء الواجهة كلها يدويًا، أبطأ بكثير لمنتج محتوى.

## البنية
- `src/` الواجهة العربية: الرئيسية، تصفح المواضيع، صفحة موضوع، الجامعات، الإعلانات، المفضلة/الإعدادات.
- `src-tauri/` نواة Rust: أوامر `fetch_home` و`fetch_topics` و`fetch_topic` و`fetch_universities` و`fetch_announcements` تجلب من واجهة الموبايل العامة للقراءة فقط `https://docmathdz.dev/api/mobile/v1/*` (مواضيع منشورة، جامعات، تخصصات، إعلانات، محاضرات، إحصاءات).
- المفضلة والتخزين المؤقت دون اتصال في `localStorage`: عند تعذر الاتصال يعرض التطبيق آخر بيانات محفوظة.

## التشغيل والبناء
المتطلبات: Rust (مثبت عندنا تحت `~/workspace/.cargo`)، Node، JDK 17+، Android SDK + NDK، متغيرات `ANDROID_HOME` و`NDK_HOME`.

```bash
cargo install tauri-cli --version "^2"
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo tauri android init
cargo tauri android dev      # على هاتف/محاكي موصول
cargo tauri android build    # APK/AAB
```

النشر في Play يحتاج حساب مطور Google برسوم 25 دولارًا مرة واحدة وتوقيع AAB بمفتاح إصدار.

## حدود التحقق الحالية
- تم: تثبيت Rust 1.100، تنزيل التبعيات وحلّها، فحص صياغة Rust بـ rustfmt، صحة JSON.
- لم يتم: بناء APK (لا Android SDK/NDK في البيئة)، ولا `cargo check` كامل على المضيف (ينقصه GTK لسطح المكتب، غير مطلوب لأندرويد).
