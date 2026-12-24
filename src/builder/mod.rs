//! A set of builders used to make using methods on certain structs simpler to use.
//!
//! These are used when not all parameters are required, all parameters are optional, and/or sane
//! default values for required parameters can be applied by a builder.

// Option<Option<T>> is required for fields that are
// #[serde(skip_serializing_if = "Option::is_none")]
#![allow(clippy::option_option)]

#[cfg(feature = "http")]
use crate::model::ModelError;

#[cfg(feature = "http")]
pub(crate) fn check_lengths(
    content: Option<&str>,
    embeds: Option<&[CreateEmbed<'_>]>,
    stickers: usize,
) -> Result<(), ModelError> {
    use crate::model::error::Maximum;

    if let Some(content) = content {
        Maximum::MessageLength.check_overflow(content.chars().count())?;
    }

    if let Some(embeds) = embeds {
        Maximum::EmbedCount.check_overflow(embeds.len())?;

        for embed in embeds {
            Maximum::EmbedLength.check_overflow(embed.get_length())?;
        }
    }

    Maximum::StickerCount.check_overflow(stickers)
}

mod add_member;
mod attachments;
mod bot_auth_parameters;
mod create_allowed_mentions;
mod create_channel;
mod create_command;
mod create_command_permission;
mod create_components;
mod create_embed;
mod create_forum_post;
mod create_forum_tag;
mod create_interaction_response;
mod create_interaction_response_followup;
mod create_invite;
mod create_message;
pub mod create_poll;
mod create_scheduled_event;
mod create_soundboard;
mod create_stage_instance;
mod create_sticker;
mod create_thread;
mod create_webhook;
mod edit_automod_rule;
mod edit_channel;
mod edit_command;
mod edit_current_member;
mod edit_guild;
mod edit_guild_incident_actions;
mod edit_guild_welcome_screen;
mod edit_guild_widget;
mod edit_interaction_response;
mod edit_member;
mod edit_message;
mod edit_profile;
mod edit_role;
mod edit_scheduled_event;
mod edit_soundboard;
mod edit_stage_instance;
mod edit_sticker;
mod edit_thread;
mod edit_voice_state;
mod edit_webhook;
mod edit_webhook_message;
mod entitlements;
mod execute_webhook;
mod get_messages;
mod search_messages;

pub use add_member::*;
pub use attachments::*;
pub use bot_auth_parameters::*;
pub use create_allowed_mentions::*;
pub use create_channel::*;
pub use create_command::*;
pub use create_command_permission::*;
pub use create_components::*;
pub use create_embed::*;
pub use create_forum_post::*;
pub use create_forum_tag::*;
pub use create_interaction_response::*;
pub use create_interaction_response_followup::*;
pub use create_invite::*;
pub use create_message::*;
pub use create_poll::{CreatePoll, CreatePollAnswer};
pub use create_scheduled_event::*;
pub use create_soundboard::*;
pub use create_stage_instance::*;
pub use create_sticker::*;
pub use create_thread::*;
pub use create_webhook::*;
pub use edit_automod_rule::*;
pub use edit_channel::*;
pub use edit_command::*;
pub use edit_current_member::*;
pub use edit_guild::*;
pub use edit_guild_incident_actions::*;
pub use edit_guild_welcome_screen::*;
pub use edit_guild_widget::*;
pub use edit_interaction_response::*;
pub use edit_member::*;
pub use edit_message::*;
pub use edit_profile::*;
pub use edit_role::*;
pub use edit_scheduled_event::*;
pub use edit_soundboard::*;
pub use edit_stage_instance::*;
pub use edit_sticker::*;
pub use edit_thread::*;
pub use edit_voice_state::*;
pub use edit_webhook::*;
pub use edit_webhook_message::*;
pub use entitlements::*;
pub use execute_webhook::*;
pub use get_messages::*;
pub use search_messages::*;

macro_rules! button_and_select_menu_convenience_methods {
    ($self:ident $(. $components_path:tt)+) => {
        /// Adds a clickable button to this message.
        ///
        /// Convenience method that wraps [`Self::components`]. Arranges buttons in action rows
        /// automatically.
        pub fn button(mut $self, button: super::CreateButton<'a>) -> Self {
            let rows = $self$(.$components_path)+.get_or_insert_with(Cow::default).to_mut();
            if let Some(row) = rows.last_mut()
                && let super::CreateComponent::ActionRow(create_action_row) = row
                && let super::CreateActionRow { components, .. } = create_action_row
                && components.len() < 5
                && components
                    .first()
                    .is_some_and(|c| matches!(c, super::CreateActionRowComponent::ButtonVariant(_)))
            {
                components
                    .to_mut()
                    .push(super::CreateActionRowComponent::ButtonVariant(button.into()));
            } else {
                rows.push(super::CreateComponent::ActionRow(super::CreateActionRow::buttons(
                    vec![button],
                )));
            }
            $self
        }

        /// Adds a clickable overflow menu to this message.
        ///
        /// Convenience method that wraps [`Self::components`]. Arranges menus in action rows
        /// automatically.
        ///
        /// **Note**: You must set the [`IS_COMPONENTS_V2`] flag or this will error on send.
        ///
        /// [`IS_COMPONENTS_V2`]: crate::model::channel::MessageFlags::IS_COMPONENTS_V2
        pub fn overflow_menu(mut $self, overflow_menu: super::CreateOverflowMenu<'a>) -> Self {
            let rows = $self$(.$components_path)+.get_or_insert_with(Cow::default).to_mut();
            if let Some(row) = rows.last_mut()
                && let super::CreateComponent::ActionRow(create_action_row) = row
                && let super::CreateActionRow { components, .. } = create_action_row
                && components.len() < 5
                && components
                    .first()
                    .is_some_and(|c| matches!(c, super::CreateActionRowComponent::ButtonVariant(_)))
            {
                components
                    .to_mut()
                    .push(super::CreateActionRowComponent::ButtonVariant(overflow_menu.into()));
            } else {
                rows.push(super::CreateComponent::ActionRow(
                    super::CreateActionRow::button_variants(vec![overflow_menu.into()])
                ));
            }
            $self
        }

        /// Adds an interactive select menu to this message.
        ///
        /// Convenience method that wraps [`Self::components`].
        pub fn select_menu(mut $self, select_menu: super::CreateSelectMenu<'a>) -> Self {

            $self$(.$components_path)+
                .get_or_insert_with(Cow::default)
                .to_mut()
                .push(super::CreateComponent::ActionRow(super::CreateActionRow::select_menu(
                    select_menu,
                )));
            $self
        }
    };
}

use button_and_select_menu_convenience_methods;
