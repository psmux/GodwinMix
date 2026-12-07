# Viewer links

The channel itself, and its other
methods, are in [the channel methods](channels.md); a channel's `links` field
carries the same records `{id, label, url, shown, place}`.

Buttons a channel's viewers can click on its viewer page, `/watch/`. Kept on
the channel in `<stem>.channels.toml`; each change is saved and sent as
`event/channel.changed`. The how to is
[Put buttons on a channel's viewer page](../how-to/add-viewer-links.md).

| Method | Scope | Params | Answers |
|---|---|---|---|
| `channel.link.list` | read | `{id}` | `{channel, links}` |
| `channel.link.add` | admin | `{id, label, url, shown?, place?}` | `{channel, links}` |
| `channel.link.set` | admin | `{id, link, label?, url?, shown?, place?}`; only what is named moves | `{channel, links}` |
| `channel.link.remove` | admin | `{id, link}` | `{channel, links}` |

`id` is the channel and `link` the link's id, a slug of its label made unique
on the channel. `shown` is true when left out on `add`. `place` is `below`
(the default) or `over`. A label is 1 to 60 characters on one line, a channel
keeps 12 links at most, and `url` must start with `http://` or `https://`,
name a host and hold no spaces; anything else is refused with
`data.field` naming `label` or `url`.

## `GET /watch/links/{channel}`

What the viewer page reads every five seconds while it is visible:

```json
{ "channel": "sunday-service", "links": [{ "id": "give-online", "label": "Give online", "url": "https://example.org/give", "shown": true, "place": "below" }] }
```

Only shown links are in it. It needs no token, since these are the links the
operator chose to show viewers, and is sent with `Cache-Control: no-store`.
A channel that does not exist is a 404.

## The viewer page

`/watch/?channel=<channel>&link=<destination>&key=<viewer key>` plays
`/hls/channel/<channel>/<destination>/index.m3u8?key=<viewer key>`, with the
browser's own HLS where it has it and the bundled hls.js elsewhere, and draws
the shown links. It sends no referrer and loads `/custom.css` after its own
stylesheet.

