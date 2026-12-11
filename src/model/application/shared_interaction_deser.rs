use serde::Deserialize;
use serde::de::Error;

use super::{AuthorizingIntegrationOwners, InteractionContext};
use crate::model::prelude::*;

#[derive(Deserialize)]
pub(super) struct SharedInteractionDeser<Data> {
    pub id: InteractionId,
    pub application_id: ApplicationId,
    pub data: Data,
    pub guild_id: Option<GuildId>,
    pub channel: GenericInteractionChannel,
    pub channel_id: GenericChannelId,
    pub member: Option<Box<Member>>,
    pub user: Option<Box<User>>,
    pub token: FixedString,
    pub version: u8,
    pub message: Option<Box<Message>>,
    pub app_permissions: Permissions,
    pub locale: FixedString,
    pub guild_locale: Option<FixedString>,
    pub entitlements: FixedArray<Entitlement>,
    #[serde(default)]
    pub authorizing_integration_owners: AuthorizingIntegrationOwners,
    pub context: Option<InteractionContext>,
    pub attachment_size_limit: u32,
}

impl<Data> SharedInteractionDeser<Data> {
    pub fn fix_up_resolved(
        &mut self,
        resolved_fn: impl FnOnce(&mut Data) -> &mut CommandDataResolved,
    ) {
        if let Some(guild_id) = self.guild_id {
            // roles require a guild id but discord doesn't include it here
            // members are `PartialMember` so there are no promises about the presence of a guild id
            // channels are `GenericInteractionChannel` which have no guild id field
            resolved_fn(&mut self.data).roles.iter_mut().for_each(|r| r.guild_id = guild_id);
        }
    }

    pub fn take_invoker<E: Error>(&mut self) -> Result<InteractionInvoker, E> {
        if let Some(mut member) = self.member.take() {
            if let Some(guild_id) = self.guild_id {
                member.guild_id = guild_id;
            }

            Ok(InteractionInvoker::Member(member))
        } else if let Some(user) = self.user.take() {
            Ok(InteractionInvoker::User(user))
        } else {
            Err(E::missing_field("user"))
        }
    }

    pub fn take_message<E: Error>(&mut self) -> Result<Box<Message>, E> {
        if let Some(message) = self.message.take() {
            Ok(message)
        } else {
            Err(E::missing_field("message"))
        }
    }
}
