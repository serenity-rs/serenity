use serde::Serialize;
use serde::de::Error as DeError;
use serde_json::value::RawValue;

use super::shared_interaction_deser::SharedInteractionDeser;
#[cfg(feature = "model")]
use crate::builder::{
    CreateInteractionResponse,
    CreateInteractionResponseFollowup,
    CreateInteractionResponseMessage,
    EditInteractionResponse,
};
#[cfg(feature = "model")]
use crate::http::Http;
use crate::model::prelude::*;

/// An interaction triggered by a modal submit.
///
/// [Discord docs](https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-object).
#[cfg_attr(feature = "typesize", derive(typesize::derive::TypeSize))]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(not(feature = "unstable_exhaustive_types"), non_exhaustive)]
pub struct ModalInteraction {
    /// Id of the interaction.
    pub id: InteractionId,
    /// Id of the application this interaction is for.
    pub application_id: ApplicationId,
    /// The data of the interaction which was triggered.
    pub data: ModalInteractionData,
    /// The guild Id this interaction was sent from, if there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// Channel that the interaction was sent from.
    pub channel: GenericInteractionChannel,
    /// The channel Id this interaction was sent from.
    pub channel_id: GenericChannelId,
    /// The invoking user or member.
    #[serde(flatten)]
    pub invoker: InteractionInvoker,
    /// A continuation token for responding to the interaction.
    pub token: FixedString,
    /// Always `1`.
    pub version: u8,
    /// The message this interaction was triggered by
    ///
    /// **Note**: Does not exist if the modal interaction originates from an application command
    /// interaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Box<Message>>,
    /// Permissions the app or bot has within the channel the interaction was sent from.
    pub app_permissions: Permissions,
    /// The selected language of the invoking user.
    pub locale: FixedString,
    /// The guild's preferred locale.
    pub guild_locale: Option<FixedString>,
    /// For monetized applications, any entitlements of the invoking user.
    pub entitlements: FixedArray<Entitlement>,
    /// Attachment size limit in bytes.
    pub attachment_size_limit: u32,
}

impl ModalInteraction {
    /// Gets the `user` object for the invoking user.
    #[must_use]
    pub fn user(&self) -> &User {
        self.invoker.user()
    }

    /// Gets the `member` data for the invoking user.
    ///
    /// **Note**: It is only present if the interaction is triggered in a guild.
    #[must_use]
    pub fn member(&self) -> Option<&Member> {
        self.invoker.member()
    }
}

#[cfg(feature = "model")]
impl ModalInteraction {
    /// Gets the interaction response.
    ///
    /// # Errors
    ///
    /// Returns an [`Error::Http`] if there is no interaction response.
    pub async fn get_response(&self, http: &Http) -> Result<Message> {
        http.get_original_interaction_response(&self.token).await
    }

    /// Creates a response to the interaction received.
    ///
    /// **Note**: Message contents must be under 2000 unicode code points.
    ///
    /// # Errors
    ///
    /// Returns an [`Error::Model`] if the message content is too long. May also return an
    /// [`Error::Http`] if the API returns an error, or an [`Error::Json`] if there is an error in
    /// deserializing the API response.
    pub async fn create_response(
        &self,
        http: &Http,
        builder: CreateInteractionResponse<'_>,
    ) -> Result<()> {
        builder.execute(http, self.id, &self.token).await
    }

    /// Edits the initial interaction response.
    ///
    /// **Note**: Message contents must be under 2000 unicode code points.
    ///
    /// # Errors
    ///
    /// Returns an [`Error::Model`] if the message content is too long. May also return an
    /// [`Error::Http`] if the API returns an error, or an [`Error::Json`] if there is an error in
    /// deserializing the API response.
    pub async fn edit_response(
        &self,
        http: &Http,
        builder: EditInteractionResponse<'_>,
    ) -> Result<Message> {
        builder.execute(http, &self.token).await
    }

    /// Deletes the initial interaction response.
    ///
    /// Does not work on ephemeral messages.
    ///
    /// # Errors
    ///
    /// May return [`Error::Http`] if the API returns an error. Such as if the response was already
    /// deleted.
    pub async fn delete_response(&self, http: &Http) -> Result<()> {
        http.delete_original_interaction_response(&self.token).await
    }

    /// Creates a followup response to the response sent.
    ///
    /// **Note**: Message contents must be under 2000 unicode code points.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Model`] if the content is too long. May also return [`Error::Http`] if the
    /// API returns an error, or [`Error::Json`] if there is an error in deserializing the
    /// response.
    pub async fn create_followup(
        &self,
        http: &Http,
        builder: CreateInteractionResponseFollowup<'_>,
    ) -> Result<Message> {
        builder.execute(http, None, &self.token).await
    }

    /// Edits a followup response to the response sent.
    ///
    /// **Note**: Message contents must be under 2000 unicode code points.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Model`] if the content is too long. May also return [`Error::Http`] if the
    /// API returns an error, or [`Error::Json`] if there is an error in deserializing the
    /// response.
    pub async fn edit_followup(
        &self,
        http: &Http,
        message_id: MessageId,
        builder: CreateInteractionResponseFollowup<'_>,
    ) -> Result<Message> {
        builder.execute(http, Some(message_id), &self.token).await
    }

    /// Deletes a followup message.
    ///
    /// # Errors
    ///
    /// May return [`Error::Http`] if the API returns an error. Such as if the response was already
    /// deleted.
    pub async fn delete_followup(&self, http: &Http, message_id: MessageId) -> Result<()> {
        http.delete_followup_message(&self.token, message_id).await
    }

    /// Helper function to defer an interaction.
    ///
    /// # Errors
    ///
    /// Returns an [`Error::Http`] if the API returns an error, or an [`Error::Json`] if there is
    /// an error in deserializing the API response.
    pub async fn defer(&self, http: &Http) -> Result<()> {
        self.create_response(http, CreateInteractionResponse::Acknowledge).await
    }

    /// Helper function to defer an interaction ephemerally
    ///
    /// # Errors
    ///
    /// May also return an [`Error::Http`] if the API returns an error, or an [`Error::Json`] if
    /// there is an error in deserializing the API response.
    pub async fn defer_ephemeral(&self, http: &Http) -> Result<()> {
        let builder = CreateInteractionResponse::Defer(
            CreateInteractionResponseMessage::new().ephemeral(true),
        );
        self.create_response(http, builder).await
    }
}

// Manual impl needed to insert guild_id into resolved Role's
impl<'de> Deserialize<'de> for ModalInteraction {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> StdResult<Self, D::Error> {
        let mut shared = SharedInteractionDeser::<ModalInteractionData>::deserialize(deserializer)?;

        let invoker = shared.take_invoker()?;

        shared.fix_up_resolved(|d| &mut d.resolved);

        Ok(Self {
            id: shared.id,
            application_id: shared.application_id,
            data: shared.data,
            guild_id: shared.guild_id,
            channel: shared.channel,
            channel_id: shared.channel_id,
            invoker,
            token: shared.token,
            version: shared.version,
            message: shared.message,
            app_permissions: shared.app_permissions,
            locale: shared.locale,
            guild_locale: shared.guild_locale,
            entitlements: shared.entitlements,
            attachment_size_limit: shared.attachment_size_limit,
        })
    }
}

/// A modal submit interaction data, provided by [`ModalInteraction::data`]
///
/// [Discord docs](https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-object-modal-submit-data-structure).
#[cfg_attr(feature = "typesize", derive(typesize::derive::TypeSize))]
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(not(feature = "unstable_exhaustive_types"), non_exhaustive)]
pub struct ModalInteractionData {
    /// The custom id of the modal
    pub custom_id: FixedString,
    /// The components of the submitted modal interaction.
    pub components: FixedArray<ModalComponent>,
    /// The resolved entities from the selected options.
    #[serde(default)]
    pub resolved: CommandDataResolved,
}

/// A component which can appear inside a modal form submission.
///
/// [Discord docs](https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-object-component-interaction-response-structures)
#[cfg_attr(feature = "typesize", derive(typesize::derive::TypeSize))]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(not(feature = "unstable_exhaustive_types"), non_exhaustive)]
pub enum ModalComponent {
    TextDisplay(TextDisplay),
    Label(Label),
}

impl<'de> Deserialize<'de> for ModalComponent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct ModalComponentRaw {
            #[serde(rename = "type")]
            kind: ComponentType,
        }

        let raw_data = <&RawValue>::deserialize(deserializer)?;
        let raw = ModalComponentRaw::deserialize(raw_data).map_err(DeError::custom)?;

        match raw.kind {
            ComponentType::TextDisplay => Deserialize::deserialize(raw_data).map(Self::TextDisplay),
            ComponentType::Label => Deserialize::deserialize(raw_data).map(Self::Label),
            ComponentType(i) => {
                return Err(DeError::custom(format_args!("Unknown modal component type {i}")));
            },
        }
        .map_err(DeError::custom)
    }
}
