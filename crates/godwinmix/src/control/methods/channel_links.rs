//! `channel.link.*`: buttons a channel's viewers can click on its watch
//! page. The work is in `crate::channels::links`.

use super::channels::run;
use super::handler;
use crate::control::call::Call;
use godwinmix_protocol::channel_links::*;
use godwinmix_protocol::method::{schema_of, MethodDef, Registry, Tier};
use godwinmix_protocol::requests::IdRequest;
use godwinmix_protocol::scope::Scope;

pub fn register(reg: &mut Registry<Call>) {
    reg.register(
        MethodDef::new(
            "channel.link.list",
            Scope::Read,
            "A channel's viewer links, shown or hidden, in the order a viewer sees them.",
            handler(|call: Call, params| async move {
                let req: IdRequest = call.params(&params)?;
                run(&call, move |c| c.links(&req.id)).await
            }),
        )
        .params(schema_of::<IdRequest>)
        .result(schema_of::<ChannelLinks>),
    );
    reg.register(
        MethodDef::new(
            "channel.link.add",
            Scope::Admin,
            "Add a link viewers can click on the channel's watch page: a label and an http or \
             https address, shown at once unless `shown` is false, `below` the player or \
             `over` it. Twelve at most on a channel.",
            handler(|call: Call, params| async move {
                let req: ChannelLinkAddRequest = call.params(&params)?;
                run(&call, move |c| c.link_add(req)).await
            }),
        )
        .params(schema_of::<ChannelLinkAddRequest>)
        .result(schema_of::<ChannelLinks>)
        .not_idempotent()
        .tool(
            "add_channel_link",
            Tier::Search,
            "Put a button on a channel's watch page that viewers can click, such as a giving \
             page or the order of service: a label and an http or https address, below the \
             player or over it. Viewers watching now see it within a few seconds.",
        ),
    );
    reg.register(
        MethodDef::new(
            "channel.link.set",
            Scope::Admin,
            "Change a viewer link's label, address or place, or show or hide it with `shown`. \
             Viewers watching now see the change within a few seconds. Only what is named moves.",
            handler(|call: Call, params| async move {
                let req: ChannelLinkSetRequest = call.params(&params)?;
                run(&call, move |c| c.link_set(req)).await
            }),
        )
        .params(schema_of::<ChannelLinkSetRequest>)
        .result(schema_of::<ChannelLinks>)
        .tool(
            "set_channel_link",
            Tier::Search,
            "Show or hide a button on a channel's watch page, or change its label, address or \
             place. Use list_channels to find the channel and its links' ids.",
        ),
    );
    reg.register(
        MethodDef::new(
            "channel.link.remove",
            Scope::Admin,
            "Take a viewer link off a channel for good. To take it off the page for now, set \
             `shown` false with channel.link.set instead.",
            handler(|call: Call, params| async move {
                let req: ChannelLinkRemoveRequest = call.params(&params)?;
                run(&call, move |c| c.link_remove(req)).await
            }),
        )
        .params(schema_of::<ChannelLinkRemoveRequest>)
        .result(schema_of::<ChannelLinks>)
        .destructive(),
    );
}
