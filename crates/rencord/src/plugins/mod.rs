//! Built-in Rencord plugins. To add one: implement [`crate::Plugin`] in a new
//! module and register it in [`builtin`].

mod always_trust;
mod anonymise_file_names;
pub mod better_gif_picker;
mod better_nsfw_tag;
mod clear_urls;
pub mod copy_emoji_markdown;
pub mod custom_rpc;
pub mod decor;
pub mod disable_call_idle;
pub mod fake_nitro;
pub mod fake_profile_themes;
mod game_activity_toggle;
mod member_count;
mod message_logger;
pub mod message_select;
mod no_blocked_messages;
mod no_reply_mention;
pub mod oneko;
pub mod platform_indicators;
mod reverse_image_search;
mod send_timestamps;
mod silent_message_toggle;
mod silent_typing;
pub mod streamer_mode_on_stream;
pub mod summaries;
mod text_replace;
mod translate;
pub mod ui_plugins;
mod unindent;
pub mod unlocked_avatar_zoom;
pub mod usrbg;

pub use always_trust::AlwaysTrust;
pub use anonymise_file_names::AnonymiseFileNames;
pub use better_gif_picker::BetterGifPicker;
pub use better_nsfw_tag::BetterNsfwTag;
pub use clear_urls::ClearUrls;
pub use copy_emoji_markdown::CopyEmojiMarkdown;
pub use custom_rpc::CustomRpc;
pub use decor::Decor;
pub use disable_call_idle::DisableCallIdle;
pub use fake_nitro::FakeNitro;
pub use fake_profile_themes::FakeProfileThemes;
pub use game_activity_toggle::GameActivityToggle;
pub use member_count::MemberCount;
pub use message_logger::MessageLogger;
pub use message_select::MessageSelect;
pub use no_blocked_messages::NoBlockedMessages;
pub use no_reply_mention::NoReplyMention;
pub use oneko::Oneko;
pub use platform_indicators::PlatformIndicators;
pub use reverse_image_search::ReverseImageSearch;
pub use send_timestamps::SendTimestamps;
pub use silent_message_toggle::SilentMessageToggle;
pub use silent_typing::SilentTyping;
pub use streamer_mode_on_stream::StreamerModeOnStream;
pub use summaries::Summaries;
pub use text_replace::TextReplace;
pub use translate::Translate;
pub use ui_plugins::{CallTimer, ReadAllNotificationsButton, ShowMeYourName, TypingIndicator};
pub use unindent::Unindent;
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
        Box::new(SendTimestamps),
        Box::new(MemberCount),
        Box::new(PlatformIndicators),
        Box::new(AnonymiseFileNames),
        Box::new(Unindent),
        Box::new(ReverseImageSearch),
        Box::new(Translate),
        Box::new(SilentMessageToggle),
        Box::new(ReadAllNotificationsButton),
        Box::new(ShowMeYourName),
        Box::new(TypingIndicator),
        Box::new(CallTimer),
        Box::new(AlwaysTrust),
        Box::new(NoBlockedMessages),
        Box::new(BetterNsfwTag),
        Box::new(GameActivityToggle),
        Box::new(BetterGifPicker),
        Box::new(CopyEmojiMarkdown),
        Box::new(CustomRpc),
        Box::new(Decor),
        Box::new(DisableCallIdle),
        Box::new(FakeNitro),
        Box::new(FakeProfileThemes),
        Box::new(Oneko),
        Box::new(StreamerModeOnStream),
        Box::new(Summaries),
        Box::new(UnlockedAvatarZoom),
        Box::new(Usrbg),
    ]
}
