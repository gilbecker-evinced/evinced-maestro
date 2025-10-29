#[cfg(feature = "logging")]
pub fn tracing_init() {
    use std::sync::Once;
    use tracing_subscriber::{
        filter::FilterFn, fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Registry,
    };

    static TRACING_INIT: Once = Once::new();

    TRACING_INIT.call_once(|| {
        let fmt_layer = fmt::layer()
            .fmt_fields(fmt::format::DefaultFields::new())
            .with_line_number(false)
            .with_file(false)
            .with_ansi(false)
            .with_level(false)
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::NONE)
            .without_time()
            .compact();

        let registry = Registry::default().with(FilterFn::new(move |metadata| {
            // exclude known dependency logs
            !["handlebars", "jni"]
                .iter()
                .any(|target| metadata.target().contains(target))
        }));

        let env_filter =
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));

        registry.with(fmt_layer).with(env_filter).init();
    });
}
