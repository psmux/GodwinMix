# Put buttons on a channel's viewer page

A channel with a watch link has a viewer page on the mixer: the player, and
under it or over it the buttons you add. A giving page, the order of service,
a sign up form. You can show or hide each one during the stream, and people
already watching see the change within five seconds, without reloading.

You need a channel with a watch link switched on. If you do not have one yet,
see [Record a channel and share a watch link](record-a-channel.md).

## Send viewers the page

The watch link's card on the Channels tab has a line **Viewer page, with your
buttons**, with **Copy**. The address looks like

```
http://192.168.1.20:8080/watch/?channel=sunday-service&link=watch-link&key=...
```

It carries the same viewer key as the watch link, and opens nothing else on
the mixer. Send that address, or put it on a poster, rather than the bare
`.m3u8` link when you want viewers to see the buttons.

## Add a button

Under the watch link's card, **Buttons on the viewer page** has a row to fill:

1. Type the label, `Give online`.
2. Type the address, `https://example.org/give`. It has to start with
   `http://` or `https://`; anything else is refused with that sentence.
3. Pick **Below the player** or **Over the picture**.
4. Press **Add the button**.

It is shown at once. Each button in the list has a box to show or hide it,
a choice of place, and **Remove**. Hiding keeps it for next time; removing
forgets it. A channel keeps twelve at most, and a label is up to 60
characters.

On the viewer page a button opens its address in a new tab. The label is put
in as text, never as markup, and the link carries `rel="noopener noreferrer"`,
so the page it opens cannot reach back into the player and is not told the
viewer key.

## From a terminal, or from an agent

```sh
gmx ctl link add sunday-service "Give online" https://example.org/give
gmx ctl link add sunday-service "Order of service" https://example.org/order --over --hidden
gmx ctl link list sunday-service
gmx ctl link show sunday-service order-of-service
gmx ctl link hide sunday-service give-online
gmx ctl link remove sunday-service give-online
```

A link's id is a slug of its label, `give-online`, with `-2` added when the
channel has one already.

The methods are `channel.link.list`, `channel.link.add`, `channel.link.set`
and `channel.link.remove`, described in
[the viewer links reference](../reference/channel-links.md). An agent has
the MCP tools `add_channel_link` and `set_channel_link`, found through
`search_tools`.

## Change how the page looks

The viewer page loads the mixer's own stylesheet after its own, the one set
under Settings, Your own stylesheet. Its properties are `--watch-bg`,
`--watch-fg`, `--watch-accent`, `--watch-accent-fg` and `--watch-radius`, and
a button is `.watch-link`. See [Add a theme](add-a-theme.md).
