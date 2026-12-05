//! Built-in Rencord plugins. To add one: implement [`crate::Plugin`] in a new
//! module and register it in [`builtin`].

pub mod better_gif_picker;
pub mod call_timer;
mod clear_urls;
pub mod copy_emoji_markdown;
pub mod custom_rpc;
pub mod decor;
pub mod disable_call_idle;
pub mod fake_nitro;
pub mod fake_profile_themes;
mod message_logger;
pub mod message_select;
mod no_reply_mention;
pub mod oneko;
pub mod platform_indicators;
mod silent_typing;
pub mod streamer_mode_on_stream;
pub mod summaries;
mod text_replace;
pub mod unlocked_avatar_zoom;
pub mod usrbg;

pub use better_gif_picker::BetterGifPicker;
pub use call_timer::CallTimer;
pub use clear_urls::ClearUrls;
pub use copy_emoji_markdown::CopyEmojiMarkdown;
pub use custom_rpc::CustomRpc;
pub use decor::Decor;
pub use disable_call_idle::DisableCallIdle;
pub use fake_nitro::FakeNitro;
pub use fake_profile_themes::FakeProfileThemes;
pub use message_logger::MessageLogger;
pub use message_select::MessageSelect;
pub use no_reply_mention::NoReplyMention;
pub use oneko::Oneko;
pub use platform_indicators::PlatformIndicators;
pub use silent_typing::SilentTyping;
pub use streamer_mode_on_stream::StreamerModeOnStream;
pub use summaries::Summaries;
pub use text_replace::TextReplace;
pub use unlocked_avatar_zoom::UnlockedAvatarZoom;
pub use usrbg::Usrbg;

use crate::Plugin;

pub fn builtin() -> Vec<Box<dyn Plugin>> {
    vec![
        Box::new(MessageLogger),
        Box::new(ClearUrls),
        Box::new(MessageSelect),
        Box::new(SilentTyping),
        Box::new(NoReplyMention),
        Box::new(TextReplace),
        Box::new(BetterGifPicker),
        Box::new(CallTimer),
        Box::new(CopyEmojiMarkdown),
        Box::new(CustomRpc),
        Box::new(Decor),
        Box::new(DisableCallIdle),
        Box::new(FakeNitro),
        Box::new(FakeProfileThemes),
        Box::new(Oneko),
        Box::new(PlatformIndicators),
        Box::new(StreamerModeOnStream),
        Box::new(Summaries),
        Box::new(UnlockedAvatarZoom),
        Box::new(Usrbg),
    ]
}
