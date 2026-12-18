"""Generated from protocol.json by clients/gen/generate.py. Do not edit.

Every type, method and event the core describes in `core.api`, as Python. A
method added to the core reaches this file by running:

    python3 clients/gen/generate.py

The drift test in tests/test_generated.py fails if this file and protocol.json
have parted company.

The types here are TypedDicts, which is to say they are the shape of the JSON
on the wire and nothing more: no validation happens at runtime and a dict with
extra keys is still the right type. `total=False` throughout, because a core
one api_level ahead may leave out a field this build thinks is required.
"""

from __future__ import annotations

from typing import Any, Dict, List, Literal, Optional, TypedDict, Union

API_LEVEL = 1
API_COMPATIBLE = 1

class AccountInfo(TypedDict, total=False):
    """`account.get`: who this call is, in a person's terms."""

    accounts: bool
    # True when the mixer has at least one account, so the page signs people in with a username rather than a token.
    role: Union[Role, None]
    user: Optional[str]
    # The account this call signed in as. Absent for a token.
    via: str
    # `session` for a sign in, `token` for a bearer token, `open` for a mixer that asks for nothing.

class AccountPasswordRequest(TypedDict, total=False):
    """`account.change_password`."""

    current: str
    password: str
    # At least 8 characters.

class AdBreakRequest(TypedDict, total=False):
    """`adbreak.start`."""

    at_running_time_ms: Optional[int]
    # Programme running time to open the break on. Omit to roll now.
    return_to: Optional[str]
    # Source to rejoin afterwards. Omit to return to whatever is on air.
    uri: str
    # File path or URI of the clip to roll.

class AdStatus(TypedDict, total=False):
    """An ad break, either armed for a future cue or currently on air."""

    on_air: bool
    # False while it is prerolled and waiting for its cue.
    return_to: Optional[str]
    # Source to return to when the ad ends. None returns to the slate.
    uri: str

class AddDestinationRequest(TypedDict, total=False):
    """`channel.destination.add`. Send a channel's stream on to a platform."""

    enabled: Optional[bool]
    # On by default.
    id: str
    # The channel.
    key: Optional[str]
    # The stream key. Write only: no method reads it back.
    label: Optional[str]
    # What the list calls it. The platform's name when left out.
    platform: str
    # youtube, facebook, twitch, custom or srt; or `file` to record the stream on this machine, or `hls` to serve it as a watch link.
    rendition: Union[RenditionChoice, None]
    # Convert the stream before sending it: `{"preset": "youtube-720p30"}` or a rendition request written out. Left out, or one the stream already matches, the stream is sent as it arrives.
    server: Optional[str]
    # The ingest address. Left out, the platform's own; custom and srt need one. For `file`, a folder on the mixer (the recordings folder when left out); for `hls`, `hls://` with params such as `?segment_ms=2000`.
    stream: Optional[str]
    # Which of the channel's streams to send. `*`, the default, is the first one live.

class AddFilterRequest(TypedDict, total=False):
    """`filter.add`."""

    id: str
    # The name this filter answers to afterwards. A slug, and yours to pick.
    params: Dict[str, Any]
    # The filter's own settings. What goes in here is the filter's business, not the core's.
    programme: bool
    # Filter the programme rather than one source.
    side: str
    # `input` puts it before the proxy boundary, where the thumbnail sees it too; `programme` puts it on this source's programme branch only.
    source: Optional[str]
    # The source to hang it on. Leave it out and set `programme` to filter everything that goes out.
    type: str
    # A filter type id, as `plugin.list` and `core.api` `kinds` report them.

class AddItemFilterRequest(TypedDict, total=False):
    """`scene.item.filter.add`."""

    draft: Optional[str]
    item: str
    name: Optional[str]
    params: Dict[str, Any]
    scene: str
    type: str
    # A filter type id, as `plugin.list` reports them.

class AddItemRequest(TypedDict, total=False):
    """`scene.item.add`."""

    content: Any
    # What the item shows: `{"source": "cam1"}`, `{"ref": "<scene id>"}` or `{"graphic": "plugin/id"}`.
    draft: Optional[str]
    # A draft id from `scene.edit.begin`, to change a working copy instead of the live document.
    enter: Any
    # How it comes in and goes out when shown or hidden on air: `{type, edge, duration_ms, easing, on_take}`, as on `scene.item.set`.
    exit: Any
    name: Optional[str]
    # What to call it. Left out, a source item is named after its source, because a model reasons about words.
    scene: str
    transform: Any
    # Where it goes. Left out, the next free cell of a grid over what is already there, so a drop on a scene never needs a dialog.
    visible: Optional[bool]
    # `false` adds it hidden, so a graphic can be put on a scene that is on air and shown later with its `enter`. Left out, it is shown.

class AddOutputRequest(TypedDict, total=False):
    """`output.add`. The id and the URL are the whole of it for an RTMP destination; anything else a kind understands rides in `params`."""

    id: str
    # Stable id for this destination.
    policy: Optional[str]
    # Reconnect policy: "own" retries quickly, for servers you run; "cdn" backs off harder, for platforms that penalise hammering.
    rendition: Optional[Dict[str, Any]]
    # What to make from the programme for this destination: a rendition request or `{"preset": "youtube-720p30"}` (`rendition.presets` lists them). Absent means the programme encoder, at no extra cost.
    uri: str
    # rtmp:// or rtmps:// URL including the stream key. Left out for a kind with no address of its own, such as `hls/output`, which is served from the control port.

class AddPluginRequest(TypedDict, total=False):
    """`plugin.add`."""

    source: str
    # Where the plugin comes from. One of: `owner/repo` (a GitHub release, optionally `@version`), a git URL ending in `.git`, `cargo:name`, `npm:@scope/name`, `pypi:name`, `oci:ref`, an absolute path to a directory, or a bare plugin name to look up in the marketplaces.

class AddSceneRequest(TypedDict, total=False):
    color: Optional[str]
    # A colour for every client, the tally and the Stream Deck to agree on.
    name: str

class AddSourceRequest(TypedDict, total=False):
    """`source.add`."""

    id: Optional[str]
    # Stable id used by `program.take` and `source.remove`. Lowercase letters, digits and dashes. Derived from the name or the host when omitted, with a numeric suffix if that is taken.
    kind: Optional[str]
    # "web" renders the URL as a page in the browser sidecar, the same as writing `web+` in front of it. "auto" or omitted works the protocol out from the URL.
    name: Optional[str]
    # Name shown to an operator. Defaults to the host of the URL.
    superimpose: Optional[str]
    # Websites only: "auto" lets the mixer decode the page's own video outside the browser and draw the page over the top, which saves about a CPU core. "off" is the default.
    uri: str
    # Stream URL, file path, or with kind "web" the address of a page.

class AgentStateRequest(TypedDict, total=False):
    response_format: ResponseFormat

class Alarm(TypedDict, total=False):
    """One condition that holds now."""

    detail: str
    # One sentence for a person: what was measured, and against what.
    kind: AlarmKind
    since_ms: int
    # Unix milliseconds when the condition began. For black, freeze and silence that is when the picture or sound first measured so, not when the alarm's duration ran out.

class AlarmSettings(TypedDict, total=False):
    """A show's alarms, as a person sets them from the page. Left out fields keep the measuring side's defaults; a duration of 0 switches that check off."""

    black_ms: Optional[int]
    enabled: Optional[bool]
    # Whether black, freeze and silence are watched at all. Left out: on for a show without compositing, off for one that composites.
    freeze_ms: Optional[int]
    silence_dbfs: Optional[float]
    # The peak level under which sound counts as quiet.
    silence_ms: Optional[int]

class AngleStatus(TypedDict, total=False):
    """One angle's ring, as it stands."""

    bytes: int
    # Bytes of encoded picture and sound held.
    dropped: int
    # Frames the angle's encoder could not keep up with and dropped. The source and the programme lose none.
    encoder: str
    # The encoder this angle is written with, or `shared` when it reads the programme encoder's own output.
    gops: int
    # Whole groups of pictures held. The ring drops the oldest one at a time.
    held_secs: float
    # Seconds of picture held, from the oldest keyframe to the newest frame.
    id: str
    # The source id, or `programme`.
    waiting: Optional[str]
    # Why this angle holds nothing, when it does not: the source is not there, or has not sent a picture yet.

class ApplyDraftRequest(TypedDict, total=False):
    """`scene.edit.apply`."""

    draft: str
    force: bool
    # Apply even though the scene changed after the draft was taken, which replaces those changes with the draft. Without it such an apply is refused with the changes listed in `data.conflicts`.

class ApplyGraphicRequest(TypedDict, total=False):
    """`scene.apply_graphic`."""

    frame: bool
    # Answer with a still of the armed scene as well as the records.
    graphic: str
    # The graphic to fill, `ograf/lower-third`.
    item: Optional[str]
    # Which placement, by the name you gave the item or by its id. Left out, every placement of this graphic is filled.
    play: bool
    # Bring it on after filling it in.
    stop: bool
    # Take it off.
    values: Dict[str, Any]
    # The fields, by name. `scene.item.schema` says which there are.

class ApplyLayoutRequest(TypedDict, total=False):
    """`scene.apply_layout`."""

    duration_ms: Optional[int]
    # How long the change takes, in milliseconds. 0 is a cut.
    easing: Optional[str]
    layout: str
    # A layout name from `scene.layout.list`.
    name: Optional[str]
    scene: Optional[str]
    # The scene to apply it to. Left out, a new one is made. Applying onto an existing scene keeps the item ids, so an animated layout change is a property ramp rather than a cut.
    values: Dict[str, Any]
    # The layout's parameters by name: its source slots and its numbers.

class ApplyRequest(TypedDict, total=False):
    dry_run: bool
    # Work out the plan and write nothing.
    force: bool
    # Take the preset's value wherever the operator already has one.
    keep_sources: bool
    # Leave the operator's sources and outputs alone.
    name: str
    # A preset name, or a path to a directory holding `gmx-plugin.toml`.

class ApplyResult(TypedDict, total=False):
    """What `preset.apply` answers with."""

    applied: Any
    # Present when the preset was actually applied.
    dry_run: bool
    # True when nothing was written because `dry_run` was set.
    live: List[str]
    # The sources and outputs this core picked up without a restart.
    needs_restart: List[str]
    # What still needs a restart, in plain words. Empty is the good case.
    plan: Any
    # The whole plan, as JSON. The same object `preset.list` rows point at.

class Asset(TypedDict, total=False):
    """A file the collection carries with it."""

    path: str
    # Relative to the collection root, always.
    sha256: Optional[str]
    size: Optional[int]

class AudioDevice(TypedDict, total=False):
    """One sound card a bus can be played on."""

    api: Optional[str]
    # The platform's sound API, when it says: `osxaudio`, `wasapi2`, `pulse`, `alsa`.
    id: str
    # The id `device` takes, the most stable thing the platform says about it.
    index: int
    # Its number in this list, which `device` also takes.
    name: str

class AudioDeviceList(TypedDict, total=False):
    """`audio.device.list`."""

    devices: List[AudioDevice]

class AudioSetParams(TypedDict, total=False):
    """`source.audio.set` takes an id as well as the levels: the id comes off the path on REST and out of the params on `/rpc`, and both land in one object."""

    gain: Optional[float]
    # The operator's fader for the whole source, 0.0 to 10.0. Omit to leave it where it is.
    id: str
    # Source id.
    media: List[Optional[float]]
    # Gain per video underneath, by position. A null entry, or a list shorter than the number of videos, leaves those alone: `[null, 0.0]` silences the second video and touches nothing else.
    muted: Optional[bool]
    # Mute the whole source. Held apart from the fader, so unmuting comes back to the level that was set.
    page: Optional[float]
    # Gain on a superimposed page's own sound.

class AudioShape(TypedDict, total=False):
    """A sound as it is."""

    bitrate_kbps: int
    # 0 when unknown.
    channels: int
    codec: AudioCodec
    sample_rate: int

class AudioStatus(TypedDict, total=False):
    """The audio desk as `audio.bus.list` and the status snapshot report it."""

    buses: List[BusStatus]
    cue: List[str]
    # The sources marked cue, in the order they were marked.
    master: MasterConfig

class AudioWant(TypedDict, total=False):
    """The audio an output wants. Every field left out is taken from the source."""

    bitrate_kbps: Optional[int]
    channels: Optional[int]
    codec: Union[AudioCodec, None]
    sample_rate: Optional[int]
    tracks: Union[Tracks, None]
    # The first sound track alone (when left out), or every one the source carries, each converted on its own at its own channel count unless `channels` says otherwise.

class BackendInfo(TypedDict, total=False):
    audio_decoder: str
    audio_encoder: str
    hardware_accelerated: bool
    video_decoder: str
    video_encoder: str

class BackupInput(TypedDict, total=False):
    """An input's backup: an input with no backup of its own."""

    params: Optional[Dict[str, Any]]
    program: Optional[int]
    uri: str

class BackupRequest(TypedDict, total=False):
    """`source.backup.return` and `source.backup.stay`: the source by id."""

    id: str
    # The source that went down, not its backup.

class BackupState(TypedDict, total=False):
    """`backup` on a source's status, present when it has `on_loss`."""

    lost_ms: Optional[int]
    # How long this source has had no picture, while it has none.
    never_live: bool
    # True while the outage is the source's first connection: it has not been live since it was added, and has gone past `stall.connect_timeout_secs` or failed. "Has not connected yet" rather than "lost".
    phase: BackupPhase
    return_in_ms: Optional[int]
    # In `returning`, how long until the source goes back on.
    showing: Optional[str]
    # The source drawn in this one's place, while one is.
    switch_in_ms: Optional[int]
    # In `lost`, how long until the backup goes on.
    warning: Optional[str]
    # Something the operator should know, such as the backup being down too, in a sentence that says what happens because of it.

class BindRequest(TypedDict, total=False):
    """`scene.item.bind`."""

    draft: Optional[str]
    item: str
    param: str
    # An expression over the collection's params and `W`, `H`. An empty string takes the binding off.
    prop: str
    # A geometry path such as `frame.w` or `position.x`.
    scene: str

class BindingAddRequest(TypedDict, total=False):
    """`feed.binding.add`: the fields of [`BindingSpec`], with anything else refused."""

    feed: str
    # The feed it reads.
    id: Optional[str]
    # A slug. Never changes. Made from the target when absent.
    join: Optional[str]
    limit: Optional[int]
    paused: bool
    select: str
    # A path into the fetched document. See [`BindingSpec`].
    template: Optional[str]
    to: BindingTarget

class BindingSetRequest(TypedDict, total=False):
    """`feed.binding.set`: only what is named changes."""

    id: str
    join: Optional[str]
    # An empty string takes the join away.
    limit: Optional[int]
    # 0 takes the limit away.
    select: Optional[str]
    template: Optional[str]
    # An empty string takes the template away.
    to: Union[BindingTarget, None]

class BindingStatus(TypedDict, total=False):
    """A binding with what it last wrote."""

    feed: str
    # The feed it reads.
    id: str
    # A slug. Never changes.
    join: Optional[str]
    # For a list: join it into one string with this between the elements.
    last_error: Optional[str]
    last_write: Optional[str]
    limit: Optional[int]
    # For a list: keep the first this many.
    paused: bool
    select: str
    # A path into the fetched document: `items[].title`, `data.home.score`, `rows[0].Name`, or a JSON pointer starting `/`. Empty is the whole document. `[]` takes every element of a list.
    template: Optional[str]
    # Words with `{path}` holes filled from what `select` picked (from each element, for a list): `{home} {home_score} : {away_score} {away}`.
    to: BindingTarget
    value: Any
    writes: int
    # Writes since the core started. A feed that has not changed adds none.

class BulkPlan(TypedDict, total=False):
    """What a batch costs, priced by the governor without taking anything."""

    assumed_input: str
    # The input every rendition was priced against, because an input's shape is known only once it arrives.
    cost: Cost
    # Every rendition of the shows that fit, summed. Copies cost nothing.
    fits: bool
    # Whether every show of the batch fits.
    have: Cost
    # What the machine has free now.

class Bundle(TypedDict, total=False):
    """What an importer is told before it reads the document."""

    assets: List[BundleAsset]
    # Every file carried, by the path inside the bundle.
    bundle_version: int
    # The envelope version. See [`BUNDLE_VERSION`].
    canvas: Canvas
    id: Id
    # The collection's own stable id, repeated here so a listing can be read without unpacking the document.
    name: str
    requires: List[Requirement]
    # Every plugin this collection needs, with the version range that will do. An importer that has none of them still gets the geometry.
    skipped: List[str]
    # What could not be carried, one line each, so a partial export is visible rather than silent.
    written_by: str
    # The build that wrote it, for a bug report.

class BundleAsset(TypedDict, total=False):
    """One file carried in the bundle."""

    id: Id
    # The asset id in the document.
    path: str
    # Relative to the bundle root, forward slashes. Never absolute: see the head of this module.
    sha256: str
    size: int

class BusConfig(TypedDict, total=False):
    """One bus: a mix of its own beside the programme. Three kinds, decided by two keys. With neither, it carries each source at the level its `sends` give it (a source with no send is not on it). With `minus`, it is the programme as heard, without that one source: a guest's return. With `cue`, it carries the sources marked cue at unity, and the programme while nothing is marked."""

    cue: bool
    # Make this the cue bus.
    device: Optional[str]
    # Play the bus on a sound card here: `default`, a device name, its id, or its number in `audio.device.list`.
    gain: float
    # The bus master, 0.0 to 10.0.
    id: str
    # A slug: `monitor`, `guest-return`, `recording-b`.
    minus: Optional[str]
    # Make this bus the programme without this source.
    muted: bool
    name: Optional[str]
    # What the desk shows. The id when left out.
    sends: Dict[str, Any]
    # Level per source id, 0.0 to 10.0, after the source's own fader and mute. Read only on a bus with neither `minus` nor `cue`.

class BusIdRequest(TypedDict, total=False):
    """`audio.bus.remove`, and anything else that names one bus."""

    id: str

class BusSetRequest(TypedDict, total=False):
    """`audio.bus.set`. Only what is named moves. `device: ""` stops playing it on a sound card, and `minus: ""` makes a mix minus bus an ordinary one."""

    device: Optional[str]
    gain: Optional[float]
    id: str
    minus: Optional[str]
    muted: Optional[bool]
    name: Optional[str]

class BusStatus(TypedDict, total=False):
    """One bus and what is using it."""

    cue: bool
    # Make this the cue bus.
    device: Optional[str]
    # Play the bus on a sound card here: `default`, a device name, its id, or its number in `audio.device.list`.
    device_state: Optional[str]
    # The device it is playing on, once it opened, or why it is not.
    gain: float
    # The bus master, 0.0 to 10.0.
    id: str
    # A slug: `monitor`, `guest-return`, `recording-b`.
    kind: str
    # `sends`, `minus` or `cue`.
    listen: str
    # Where to hear it in a browser: `/pcm/bus:<id>` or `/opus/bus:<id>`.
    minus: Optional[str]
    # Make this bus the programme without this source.
    muted: bool
    name: Optional[str]
    # What the desk shows. The id when left out.
    outputs: List[str]
    # The outputs that take their sound from this bus.
    sends: Dict[str, Any]
    # Level per source id, 0.0 to 10.0, after the source's own fader and mute. Read only on a bus with neither `minus` nor `cue`.

class CalibrateRequest(TypedDict, total=False):
    """`governor.calibrate`."""

    confirm: bool
    # Measure even though something is on air. The measurement takes a few seconds of every core and can cost what is on air frames.

class CalibrateResult(TypedDict, total=False):
    started: bool

class Canvas(TypedDict, total=False):
    """The output raster. One per collection in this release; 11 section 1 leaves room for several."""

    fps: int
    height: int
    width: int

class CanvasInfo(TypedDict, total=False):
    """The canvas every source is scaled onto and every output leaves by."""

    fps: int
    # Frames a second to the nearest whole frame: 30 for 29.97.
    fps_fraction: Optional[List[int]]
    # The exact rate as numerator and denominator, when it is not whole: `[30000, 1001]` for 29.97. Absent for a whole rate.
    height: int
    width: int

class CellAssignment(TypedDict, total=False):
    h: int
    index: int
    source: Optional[str]
    # None means this cell is the program return.
    w: int
    x: int
    y: int

class CertificateGenerateRequest(TypedDict, total=False):
    """`channel.certificate.generate`: a self signed certificate."""

    names: List[str]
    # Host names and addresses it is for. Defaults to this machine's address, `localhost` and `127.0.0.1`.

class CertificateInfo(TypedDict, total=False):
    """The certificate RTMPS answers with. The private key never leaves the core."""

    created: str
    # When it was set, RFC 3339 in UTC.
    fingerprint: str
    # SHA-256 of the certificate, as colon separated hex, to compare with what an encoder shows.
    names: List[str]
    # The names it was made for, for a self signed one.
    source: str
    # `uploaded`, or `self_signed` for one the mixer made.

class CertificateSetRequest(TypedDict, total=False):
    """`channel.certificate.set`: a certificate and its private key, as PEM."""

    cert: str
    # The certificate, and any chain after it, as PEM.
    key: str
    # Its private key, as PEM.

class Change(TypedDict, total=False):
    """One thing an import does or would do."""

    action: str
    # `add`, `replace`, `remove`, `keep`, `rename`, `set`, `wait`, `skip` or `missing`.
    id: str
    # The id, key, scene name or clip name, as the file has it.
    note: Optional[str]
    part: str
    # `setting`, `source`, `output`, `channel`, `scene` or `media`.
    to: Optional[str]
    # The new id or name, for a rename.

class Channel(TypedDict, total=False):
    """A named place encoders publish to, over every protocol it has switched on."""

    app: str
    # The RTMP application name: the path segment after the port.
    auto_source: bool
    # A stream that goes live becomes a mixer source by itself.
    destinations: List[Destination]
    # Where the channel's streams are sent on to, with what each is doing. Changed by `channel.destination.*`.
    enabled: bool
    # Off turns every publisher away with a sentence saying so.
    feed: ChannelFeed
    # What gives the channel its picture, and how that is going. A channel made before feeds existed is fed by an encoder.
    id: str
    # A slug, and never changes once the channel exists.
    key_mode: KeyMode
    keys: List[ChannelKey]
    # The keys as hints, never the key itself: a read token sees only these.
    links: List[ChannelLink]
    # Links its viewers can click on its watch page. Changed by `channel.link.*`.
    name: str
    # What a person calls it.
    protocols: List[ChannelProtocol]
    # The protocols it takes publishers over, besides RTMPS.
    publish: ChannelPublish
    rtmps: Rtmps
    # RTMPS, on a port of its own, when a person has turned it on.
    streams: List[ChannelStream]
    # Live streams, and streams that left while a scene still holds their source.

class ChannelAddRequest(TypedDict, total=False):
    """`channel.add`."""

    app: Optional[str]
    # The application name encoders put after the port, as they already type it: `Church`, or `Youth Hall`. Defaults to a slug of the name. Matched without regard to case, so two channels cannot differ only in case.
    auto_source: Optional[bool]
    feed: Union[FeedRequest, None]
    # What feeds it. An encoder when left out.
    key_mode: Union[KeyMode, None]
    name: str
    protocols: Optional[List[ChannelProtocol]]
    # Defaults to RTMP alone.
    secret: Optional[str]
    # The first key's secret, when encoders already send one (the password after `?psk=`): 6 to 128 letters, digits, `-`, `_`, `.`, `~` or single spaces between them. Left out, the mixer makes one.

class ChannelAddRequest2(TypedDict, total=False):
    """`headend.channel.add`: one channel or many, made in one go."""

    channels: List[HeadendChannel]
    dry_run: bool
    # True: check them and price them, and make nothing. Left out: false.

class ChannelAdded(TypedDict, total=False):
    """What `channel.add` answers: the channel and its first key."""

    channel: Channel
    key: NewKey

class ChannelBackup(TypedDict, total=False):
    """A channel's backup input: an input with no backup of its own."""

    interface: Optional[str]
    params: Dict[str, Any]
    program: Optional[int]
    uri: str

class ChannelBulkRequest(TypedDict, total=False):
    """`headend.channel.bulk`: the same change to many channels."""

    custom: Union[TranscodeProfile, None]
    # With `profile` `custom`: the conversion every one of them takes.
    enabled: Optional[bool]
    gpu: Union[GpuPick, None]
    # Put every one of them on this GPU, or `"auto"` to spread them over every card by load. `auto` places them again at once, which restarts the ones that move.
    interface: Optional[str]
    # Join every multicast input on this card. Empty: the default route's.
    names: List[str]
    profile: Optional[str]
    # A profile for every one of them.
    video_overrides: Union[VideoWant, None]
    # Every one of them takes these picture settings over its profile's (see `HeadendChannel.video_overrides`), in place of any it had. `{}` clears them, so each takes its profile as it is.

class ChannelChange(TypedDict, total=False):
    """What an add, an update or a removal did."""

    done: List[str]
    # The channels made, changed or removed, by name.
    dry_run: bool
    refused: List[ShowRefused]
    # Each one that was not, with why. `index` is its place in the request.
    restarted: List[str]
    # Channels whose show had to be made again (input or conversion moved).

class ChannelEntry(TypedDict, total=False):
    """A channel as `headend.channel.list` answers it."""

    channel: HeadendChannel
    detached_from: Optional[str]
    # Set for a channel that came from the followed file and was edited here: the file it no longer follows. `headend.channel.follow` hands it back.
    follows: Optional[str]
    # Set for a stream of the Flussonic config this station follows: the file. An edit here takes the channel out of the file's hands (see `headend.channel.update`).
    on_gpu: Optional[int]
    # The GPU its conversion runs on now, once planned on one.
    show: Optional[str]
    # The show it runs as, once made.

class ChannelFeed(TypedDict, total=False):
    """A channel's feed as a list shows it."""

    error: Optional[str]
    # What went wrong last, in words, while it is not live.
    kind: FeedKind
    output: Optional[str]
    # The output in that show that publishes the programme here, for `programme`: `to-channel-<channel id>`.
    retry_in_ms: Optional[int]
    # When a pull that dropped is tried next, in milliseconds from now.
    show: Optional[str]
    # The show whose programme feeds it, for `programme`.
    state: FeedState
    uri_host: Optional[str]
    # Scheme, host and port of the pull address, for `pull`.

class ChannelHls(TypedDict, total=False):
    """The channel's HLS output, which every channel has."""

    access: str
    # `open` (the default): no viewer key, answered on loopback and private addresses only, for a gateway or cache that checks its own. `keyed`: a viewer key in every link.
    segment_ms: int
    # The longest a segment may be, in milliseconds. Cut at a keyframe.
    segments: str
    # `both` (MPEG-TS and CMAF, the default), `ts` or `cmaf`.
    window: Optional[int]
    # Seconds of segments kept in the playlist. Left out: the packager's.

class ChannelInput(TypedDict, total=False):
    """Where a channel's programme comes from."""

    backup: Union[ChannelBackup, None]
    # A second input, taken when this one stops and let go when it comes back.
    interface: Optional[str]
    # The network card a multicast group is joined on, by name or by one of its IPv4 addresses. Left out: the one the default route uses.
    params: Dict[str, Any]
    # Further params the input takes, as `docs/reference/direct-inputs.md` lists them: `passphrase` and `latency_ms` for SRT, `transport` for RTSP, `stall_ms` and `return_ms` for the switch to the backup.
    program: Optional[int]
    # The MPEG-TS program number to take from a feed that carries several. Left out: the first.
    uri: str
    # The address, as a direct show's input takes it: `udp://@239.0.0.1:5000` (multicast), `udp://0.0.0.0:5000` (unicast to this machine), `rtp://@239.0.0.1:5000`, `srt://192.0.2.10:9000`, `srt://@:9000`, `rtmp://host/app/key`, `rtsp://192.0.2.20/stream1`, `https://example.com/live/index.m3u8` or `file:///clips/loop.ts`.

class ChannelKey(TypedDict, total=False):
    """One key, as a list shows it."""

    created: str
    # When it was made, RFC 3339 in UTC.
    hint: str
    # The last four characters, so a person can tell two keys apart.
    id: str
    imported: bool
    # True when a person typed the secret (`secret` on `channel.add` or `channel.key.add`), usually to keep a password their encoders already send; false when the mixer made it.
    label: str

class ChannelKeyAddRequest(TypedDict, total=False):
    """`channel.key.add`."""

    id: str
    label: Optional[str]
    secret: Optional[str]
    # The secret to keep, when encoders already send one. The same rule as `secret` on `channel.add`. Left out, the mixer makes one.

class ChannelKeyRemoveRequest(TypedDict, total=False):
    """`channel.key.remove`."""

    id: str
    key: str

class ChannelKeyRevealRequest(TypedDict, total=False):
    """`channel.key.reveal`: one key of one channel."""

    id: str
    key: str

class ChannelLink(TypedDict, total=False):
    """One link on a channel."""

    id: str
    # A slug made from the label, unique on its channel.
    label: str
    # What the button says: `Give online`, `Order of service`.
    place: LinkPlace
    shown: bool
    # Whether viewers see it now.
    url: str
    # Where it goes. Always `http://` or `https://`.

class ChannelLinkAddRequest(TypedDict, total=False):
    """`channel.link.add`."""

    id: str
    # The channel.
    label: str
    place: Union[LinkPlace, None]
    # `below` the player (the default) or `over` it.
    shown: Optional[bool]
    # Shown to viewers straight away. True when left out.
    url: str
    # An `http://` or `https://` address.

class ChannelLinkRemoveRequest(TypedDict, total=False):
    """`channel.link.remove`."""

    id: str
    # The channel.
    link: str
    # The link's id.

class ChannelLinkSetRequest(TypedDict, total=False):
    """`channel.link.set`: only what is named moves."""

    id: str
    # The channel.
    label: Optional[str]
    link: str
    # The link's id, from `channel.link.list`.
    place: Union[LinkPlace, None]
    shown: Optional[bool]
    # Show it to viewers, or hide it, without forgetting it.
    url: Optional[str]

class ChannelLinks(TypedDict, total=False):
    """What `channel.link.*` answers: the channel's links, in the order a viewer sees them."""

    channel: str
    links: List[ChannelLink]

class ChannelList(TypedDict, total=False):
    """`channel.list`."""

    certificate: Union[CertificateInfo, None]
    # The certificate RTMPS answers with, when there is one.
    channels: List[Channel]
    hosts: List[str]
    # The addresses an encoder can reach this machine at, first one first.
    listeners: List[Listener]
    # Every listener a channel needs, open or not, and why: the ports this mixer has open for ingest, and the channels each is open for.
    rtmp: RtmpInfo

class ChannelNames(TypedDict, total=False):
    """`headend.channel.remove` and `headend.channel.follow`."""

    names: List[str]

class ChannelOutput(TypedDict, total=False):
    """One output beside the HLS one: a UDP multicast or unicast out, an SRT or RTMP push."""

    copy: bool
    # True: sent as the input comes, whatever the channel's profile. Left out: the same conversion as the HLS output.
    id: str
    # A slug, unique in the channel. Left out: `push-1`, `push-2` in order.
    uri: str
    # `udp://239.0.1.1:5000`, `srt://192.0.2.30:9000`, `rtmp://host/app/key`.

class ChannelPublish(TypedDict, total=False):
    """Where an encoder is pointed."""

    addresses: List[PublishAddress]
    # The same for every protocol the channel has on, RTMP first.
    example: str
    # `<server>/main?psk=<key>`, with `<key>` left for the person to fill.
    server: str
    # `rtmp://<first address>:<port>/<app>`.

class ChannelRemoved(TypedDict, total=False):
    """What `channel.remove` answers."""

    removed: str

class ChannelSetRequest(TypedDict, total=False):
    """`channel.set`: only what is named moves."""

    app: Optional[str]
    auto_source: Optional[bool]
    enabled: Optional[bool]
    feed: Union[FeedRequest, None]
    # What feeds it: this mixer's programme, an encoder, or a pull.
    id: str
    key_mode: Union[KeyMode, None]
    name: Optional[str]
    protocols: Optional[List[ChannelProtocol]]
    # Which protocols it takes, as a whole list: `["rtmp", "srt"]`.
    rtmps: Union[Rtmps, None]
    # RTMPS on or off, and its port.

ChannelStream = TypedDict("ChannelStream", {
    "audio": "Union[StreamAudio, None]",
    "dropped_gops": "int",
    "from": "str",
    "key": "Optional[str]",
    "name": "str",
    "protocol": "Optional[str]",
    "relay": "Optional[str]",
    "since_ms": "int",
    "source": "Optional[str]",
    "source_error": "Optional[str]",
    "state": "str",
    "video": "Union[StreamVideo, None]",
}, total=False)

class ChannelThumbnailRequest(TypedDict, total=False):
    """`channel.thumbnail`."""

    id: str
    # The channel.
    stream: Optional[str]
    # Which of its streams. The first live one when left out.
    width: Optional[int]
    # Pixels across, 16 to 640, made even. 320 when left out.

class ChannelUpdateRequest(TypedDict, total=False):
    """`headend.channel.update`: one channel, replaced whole."""

    channel: HeadendChannel
    # What it becomes. A different `name` renames it, which changes its public path and makes its show again.
    name: str
    # The channel's name now.

class ConfigChanged(TypedDict, total=False):
    """One key this call changed, and when the change takes effect."""

    applies: Applies
    key: str
    note: Optional[str]
    # Said when something outside the file wins over it, such as `--bind`.

class ConfigGetRequest(TypedDict, total=False):
    keys: List[str]
    # Only these dotted keys. Empty or absent is every key.

class ConfigGetResult(TypedDict, total=False):
    keys: List[ConfigKey]
    needs_restart: List[str]
    # Every key whose new value waits for a restart, whichever keys were asked for.
    path: str
    # The config file these values are read from and written to.

class ConfigKey(TypedDict, total=False):
    """One setting as `config.get` reports it."""

    applies: Applies
    default: Any
    key: str
    # Dotted, as in `program.video_bitrate_kbps`.
    overridden_by: Optional[str]
    # What wins over the file for this key, when something does: `--bind`, or `GODWINMIX_TOKEN` in the core's environment.
    pending: bool
    # True when the file differs from what the running core uses and only a restart will close the gap.
    secret: bool
    set: Optional[bool]
    # For a secret: whether one is set. The value itself is never sent.
    source: str
    # `file` when the key is written in the config file, `default` when not.
    value: Any
    # What the config file says, or the default when it says nothing. Always null for a secret.

class ConfigResetRequest(TypedDict, total=False):
    dry_run: bool
    keys: List[str]
    # Dotted keys to take out of the config file, so their defaults apply.

class ConfigSetRequest(TypedDict, total=False):
    dry_run: bool
    # Check everything and write nothing.
    values: Dict[str, Any]
    # Dotted key to new value: `{"program.video_bitrate_kbps": 4500}`. Null puts a key back to its default. For a secret, the sentinel `"__secret__"` means leave it as it is, and an empty string clears it.

class ConfigSetResult(TypedDict, total=False):
    """What `config.set` and `config.reset` answer with."""

    applied: List[str]
    # Keys from this call in force now.
    changed: List[ConfigChanged]
    # Every key this call changed, each with its `applies`.
    dry_run: bool
    # True when nothing was written because `dry_run` was set.
    needs_restart: List[str]
    # Every key, from this call or an earlier one, whose new value waits for a restart. Empty is the good case.
    next_source: List[str]
    # Keys from this call every source added or rebuilt from now on uses.
    path: str
    # The config file written to.
    unchanged: List[str]
    # Secrets sent back as the sentinel, so left as they were.

class ConversionState(TypedDict, total=False):
    """One conversion, in flight or remembered after it finished."""

    error: Optional[str]
    # Set only on `failed`, shown to the operator verbatim: "no AAC encoder available" is worth more than "conversion failed".
    output: Optional[str]
    # The `.web.mp4` name, on `done`.
    progress: float
    # 0.0 to 1.0, position over duration, both read off the pipeline.
    state: ConversionPhase

class CoreInfo(TypedDict, total=False):
    """`core.info`: what this core is, what it can do, and where its edges are."""

    api_compatible: int
    api_level: int
    canvas: CanvasInfo
    client_id: Optional[str]
    # Who the call came from: the `source_client` this caller's scene patches carry, which is what a mirror suppresses its own echo by. `<token id>.<name>` on /rpc or with `client_id` in the envelope, the token id alone otherwise.
    core: str
    # Always "godwinmix".
    executable: Optional[str]
    # The mixer's own executable on the machine it runs on. What a surface writes into an AI agent's configuration, so the command works there whether or not the binary is on the PATH.
    features: List[str]
    # Feature strings a client can branch on: multiview, snapshot, uploads, mcp, browser, exec-sources, rehearsal, tokens.
    limits: Limits
    rehearsal: bool
    # True when the core was started with `--rehearsal`, which refuses `output.add` and accepts rehearsal tokens.
    restart: RestartInfo
    # Whether `core.restart` brings this core back, so a page can decide between a Restart button and a sentence.
    started_ms: Optional[int]
    # When the process answering started, in milliseconds since the Unix epoch. A different number from one read to the next means the mixer was restarted in between, which is how a page tells the new mixer from the old one still letting go of its port.
    supervised: bool
    # True when the core was started with `--supervised` (or `GODWINMIX_SUPERVISED=1`): a service manager, a container runtime or the desktop app starts it again after it exits.
    tls: Union[TlsInfo, None]
    # HTTPS on the control port, when it is on. Absent when `[control.tls]` is off or the certificate could not be loaded.
    token: Union[TokenInfo, None]
    # Present when the request carried a token the core recognises.
    ui: Union[UiDefaults, None]
    # What a surface should start with, when a preset chose it. Absent on a core no preset has been applied to, which is what puts the welcome panel up in the reference UI.
    version: str
    # The build's own version, as in Cargo.toml.

class Cost(TypedDict, total=False):
    """What running one piece of work costs, in units the governor adds up."""

    cpu_millicores: int
    # Thousandths of one CPU core. 1000 is one whole core.
    device_millis: int
    # Share of one hardware device, in thousandths of what it can do, when the work runs on one.
    device_sessions: int
    # Hardware encoder sessions held (consumer NVIDIA cards cap these).
    egress_kbps: int
    # Bytes per second out of the machine, in kbit/s.
    memory_mib: int
    # Resident memory the work adds, in MiB.

class CpuUse(TypedDict, total=False):
    cores: int
    measured_millicores: Optional[int]
    # What a station's processes cost now, read when asked: its own, every show process and every plugin it started. Left out by a single process core and where another process's CPU cannot be read.
    room_millicores: int
    used_millicores: int

class CreateFromAnswer(TypedDict, total=False):
    """The scene `scene.create_from` made, and what it did on the way."""

    added: List[str]
    # Sources this call added for files it was given.
    canvas: Canvas
    color: Optional[str]
    findings: List[Finding]
    # What `scene.validate` would say about it, so a client shows a warning without asking again.
    geometry: List[Geometry]
    # Where each item actually lands, after groups are flattened and references resolved. Bottom of the stack first, which is the order the compositor takes them in.
    id: Id
    key: Optional[str]
    # For a keyed layout, the colour written on the key: "#rrggbb", or "auto" when no still of the camera could be had.
    key_from: Optional[str]
    # "given", "guessed" or "auto", beside `key`.
    name: str
    records: List[Record]
    # The scene's own record and one per item, parents before children.

class CreateFromRequest(TypedDict, total=False):
    layout: Optional[str]
    # A layout name from `scene.layout.list`. Left out, the number of sources picks one.
    name: Optional[str]
    settings: Dict[str, Any]
    # Values for the layout's own settings, by name, as `scene.layout.list` lists them: for `virtual-set`, `key` ("auto" or "#rrggbb"), `presenter_scale` and `presenter_x`. A keyed layout with no `key` guesses the colour from the camera. `screen` says what is behind the presenter: "green" (the default), "blue", or "none", which cuts the person out with a model and needs no screen at all.
    sources: List[str]
    # What to lay out, in slot order. Each is a source id, a file name from the media library, or a path or URL to a picture or clip; a file becomes a source the first time and is reused after that.

class Crop(TypedDict, total=False):
    """How much of the content's own pixels to trim, normalised 0 to 1 so it survives a canvas change. vMix and CasparCG do this; OBS crops in pixels, which is why an OBS collection moved from 1080p to 720p loses its crops."""

    bottom: float
    left: float
    right: float
    top: float

class CueSetRequest(TypedDict, total=False):
    """`audio.cue.set`: mark or clear one source for the cue bus."""

    cue: bool
    solo: bool
    # Clear every other mark first, so only this source is heard: solo.
    source: str

class CutoutReadiness(TypedDict, total=False):
    """`filter.cutout`. A page asks while a cutout it can see is new, so it can say the cutout is on its way rather than show a camera that looks as if nothing happened."""

    error: Optional[str]
    # Why the last cutout that failed could not start, until one starts.
    preparing: int
    # Cutouts whose model is opening or has not answered a frame yet. Each draws nothing of the camera until it has. Preview's copy of a scene counts as well as the programme's.
    running: int
    # Cutouts cutting the person out now.

class Destination(TypedDict, total=False):
    """One destination as a client sees it. The key never appears: `has_key` says whether there is one."""

    enabled: bool
    error: Optional[str]
    # What went wrong last, in words a person can act on.
    file: Union[RecordingFile, None]
    # The file a recording destination is writing, or wrote last.
    has_key: bool
    id: str
    # A slug, unique within its channel: `youtube`, `youtube-2`.
    kbps: int
    # What is going out, in kbit/s, sound and container included. A channel's destination averages it over the last four seconds, two keyframe intervals at 2 s; others over the last second.
    key_hint: Optional[str]
    # The key's last four characters, as a channel key's `hint`, so a person can see which key is saved. Left out for a key under eight characters, where four would be half of it. Never the key itself.
    label: str
    params: Union[HlsOutputParams, None]
    # What an `hls://` output of a show without compositing was given, as `show.output.set` takes it, less the viewer key. Read while it runs.
    plan: Union[DestinationPlan, None]
    # What the plan gave it, while its stream is live.
    platform: str
    # A platform id from the table: youtube, facebook, twitch, custom, srt, or the two that stay on this machine, file and hls.
    playback: Union[Playback, None]
    # Where a player opens it, for an output this machine serves as HLS.
    reconnects: int
    # Connections lost and made again since it was switched on.
    refused: Union[DestinationRefusal, None]
    # Why it is not sending what it asked for, and what would fit.
    rendition: Union[RenditionChoice, None]
    # What it asked to be converted to. Absent: sent as it arrives.
    server: Optional[str]
    # The server as it was given, without its query or a user and password, for an edit form to show. Only for a destination whose key is kept apart from the address; left out where the key may be the address's own path, as on a whole address pasted with no key.
    since_ms: int
    # Milliseconds since `state` last changed.
    state: DestinationState
    stream: str
    # Which of the channel's streams to send. `*` is the first live one.
    uri_host: str
    # The scheme, host and port, and nothing that could carry a key.
    watch: Union[WatchWays, None]
    # For a channel's watch link: the ways its address offers viewers and the numbers LL-HLS runs on. Change them with `channel.destination.set` `ways` and `part_ms`.

class DestinationPlan(TypedDict, total=False):
    """The plan's answer for one destination."""

    audio: Union[AudioShape, None]
    encoder: Optional[str]
    # The video encoder, `h264-videotoolbox`, and why that one. Absent for a copy.
    encoder_reason: Optional[str]
    mode: DestinationMode
    nodes: List[str]
    # The plan's nodes this destination reads, so a page can show which work it shares with the channel's other destinations.
    reason: str
    # One sentence: "copied: the source's video goes out as it is", "encoded because the source is 1920x1080 and this output wants 1280x720".
    stream: str
    # The stream it was planned against, when the destination names `*`.
    video: Union[VideoShape, None]
    # What goes out.

class DestinationRefusal(TypedDict, total=False):
    """Why a destination that asked for a rendition is not sending, and what would. `error` on the destination carries the same sentence."""

    advice: List[RenditionAdvice]
    # Renditions that would fit now, largest first.
    code: str
    # `governor` (the machine has no room), `plan` (nothing here can make it), `shed` (it ran and was stopped to keep what is on air).
    have: Union[Cost, None]
    message: str
    need: Union[Cost, None]

class DestinationToOutputRequest(TypedDict, total=False):
    """`channel.destination.to_output`. Send the programme where a channel's destination points, with its key and format, without the key ever leaving the core."""

    destination: str
    # The destination's id within the channel.
    id: str
    # The channel.
    remove: bool
    # Whether to take the destination off the channel once the output is added, so an encoder sent to the channel later cannot use the same key at the same time. On unless said otherwise.
    show: Optional[str]
    # Under a station, the show that sends it. Left out, the show the connection is on, or the first show.

class Detected(TypedDict, total=False):
    found: Optional[str]
    # What was found: the command's path, or the config folder.
    installed: bool
    name: str
    tool: AgentTool

class DeviceToken(TypedDict, total=False):
    """One device token, without its secret."""

    created: str
    # When it was made, RFC 3339 in UTC.
    id: str
    # Recorded against every take in `program.history`, like any token id.
    label: str
    scope: Scope

class DeviceTotal(TypedDict, total=False):
    """Use of one hardware device by a plan."""

    millis: int
    sessions: int

class DeviceUse(TypedDict, total=False):
    id: str
    kind: str
    # `videotoolbox`, `nvidia`, `va`.
    room_millis: int
    sessions_max: Optional[int]
    # Absent when the device showed no limit.
    sessions_used: int
    used_millis: int

class DiscoverAnswer(TypedDict, total=False):
    found: List[Found]

class DiscoverRequest(TypedDict, total=False):
    """`device.discover`."""

    timeout_ms: Optional[int]
    # How long to look, shared between the devices. Two seconds by default, four and a half at most, because no method blocks for five.

class DiscoverRequest2(TypedDict, total=False):
    timeout_ms: Optional[int]
    # How long to listen. Capped at 4.5 seconds, so the call stays inside the five second ceiling every method is held to.

class DraftRecord(TypedDict, total=False):
    """`scene.edit.begin`."""

    base_seq: int
    # The document's revision when the draft was taken. An apply is refused when the scene has changed since.
    draft: str
    # Pass this as `draft` on any `scene.item.*` call to edit the copy.
    live: bool
    # True when the client asked to edit on air.
    owner: Optional[str]
    # The client that opened it.
    scene: str
    # The scene it was taken from.
    view: Union[SceneView, None]
    # The scene as it stands, so the client has something to draw at once.

class DraftRequest(TypedDict, total=False):
    """`scene.edit.apply` and `discard`."""

    draft: str

class DuplicateSceneRequest(TypedDict, total=False):
    name: Optional[str]
    # What to call the copy. A name already in use gets a number after it.
    scene: str

class DuplicateSourceRequest(TypedDict, total=False):
    """`source.duplicate`."""

    id: str
    # The source to copy.
    name: Optional[str]
    # Name for the copy. The original's name and " copy" when omitted.
    new_id: Optional[str]
    # Id for the copy. Derived from its name when omitted, with a numeric suffix if that is taken.

class EditBeginRequest(TypedDict, total=False):
    """`scene.edit.begin`."""

    live: bool
    # True to edit the scene that is on air as you go. The default is off air: the draft is applied on the next take or on an explicit apply.
    scene: str

class EnrolRequest(TypedDict, total=False):
    address: Optional[str]
    # Where the node is, for the record. The node always dials the core, so this is what `node.list` shows before it has.
    name: str
    # What the node will call itself. A slug: it goes in `place` and in the node's certificate.
    ttl_secs: Optional[int]
    # How long the token is good for. Default one hour.

class ErrorAction(TypedDict, total=False):
    """One thing a client can offer as a button. `label` is the button's text, `kind` says what pressing it does, and the other fields are the ones that kind uses. Flat rather than an enum with data, so every generated client reads every field."""

    after_ms: Optional[int]
    # `retry`: how long to wait first.
    applies: Optional[str]
    # `set-config`: what `config.get` says about the key: `live`, `next_source` or `restart`.
    command: Optional[str]
    # A command the person runs themselves, for what only the operating system can supply. A client shows it with a copy button, beside the action's own button when the kind is not `copy`.
    dialog: Optional[str]
    # `open`: a dialog, such as `settings`.
    key: Optional[str]
    # `set-config`: the dotted key. `open`: the setting to show.
    kind: ActionKind
    label: str
    # Short, in the imperative, for a person: "Turn the multiview on".
    name: Optional[str]
    # `install-plugin` and `enable-plugin`: the plugin.
    panel: Optional[str]
    # `open`: a panel by id.
    piece: Optional[str]
    # `setup`: the piece to set up, `web` or a plugin's name.
    value: Any
    # `set-config`: the value to send.

class EventIdRequest(TypedDict, total=False):
    """`replay.event.delete`, and anything else that names one event."""

    id: str

class EventList(TypedDict, total=False):
    """`replay.event.list`."""

    events: List[ReplayEvent]

class EventRenameRequest(TypedDict, total=False):
    """`replay.event.rename`."""

    id: str
    name: str

class ExportRequest(TypedDict, total=False):
    include_media: bool
    # Put the clips themselves in, as base64, rather than their names and sizes. Refused past 256 MB: copy the media folder instead.
    include_secrets: bool
    # Put stream keys, channel keys, destination addresses and the control token in the file. Off unless asked; admin scope either way.
    name: Optional[str]
    # What to call the project. Defaults to "GodwinMix project".
    page: Any
    # Whatever the page wants back when the file is opened: its layout and its settings. Carried as it is.

class ExportRequest2(TypedDict, total=False):
    """`scene.export`."""

    collection: Optional[str]
    format: Optional[str]
    # `json` for the document alone, `zip` for a bundle with its assets, or `dir` for the same bundle unpacked.
    path: Optional[str]
    # Where to write it, on the machine the mixer is running on. Required for `dir`. For `zip`, leaving it out hands the bytes back as base64.

class Ext(TypedDict, total=False):
    """The `ext` table from 03 section 6. Every key is off by default. A terminal UI takes meters and tally and declines multiview; a Stream Deck takes tally only; an agent takes nothing."""

    agent: Union[AgentExt, None]
    # `event/agent.state` when a threshold crosses or a state flips, with a snapshot URL. `true` takes the defaults from 09 section 5 item 12.
    meters: bool
    # `event/meters` at 10 per second.
    multiview: Union[MultiviewExt, None]
    # The mosaic: binary frames and `event/multiview.layout`. `false` or omitted builds nothing.
    positions: bool
    # `event/source.position` for seekable sources.
    preview: Union[PreviewExt, None]
    # The preview scene, composited in the multiview pipeline at mosaic size, or `"full"` for a full resolution preview compositor built while subscribed. See 11 section 3.
    programme: Union[ProgrammeExt, None]
    # The programme itself at full quality, for a full screen output on a projector or a second monitor: one JPEG per programme frame, at up to the canvas's size, off the raw programme tee while subscribed.
    tally: bool
    # `event/tally`.
    telemetry: Union[TelemetryExt, None]
    # `event/telemetry`: a line of numbers per tick, at 1 to 10 per second. This is what turns the probes on; nothing measures until it is here.

class FeedAddRequest(TypedDict, total=False):
    """`feed.add`: the fields of [`FeedSpec`], with anything else refused."""

    address: str
    # `http://`, `https://`, `ws://` or `wss://`. Nothing else is fetched.
    format: FeedFormat
    headers: Dict[str, Any]
    # Sent with every request, for an API key. Sealed once stored.
    id: str
    # A slug: lower case letters, digits and dashes. Never changes.
    interval_s: Optional[float]
    # Seconds between fetches of a polled feed. At least 5; 30 when absent.
    paused: bool
    timeout_s: Optional[float]
    # Seconds one fetch may take. 10 when absent.

class FeedIdRequest(TypedDict, total=False):
    """`feed.remove` and `feed.binding.remove`."""

    id: str

class FeedList(TypedDict, total=False):
    """`feed.list`."""

    bindings: List[BindingStatus]
    feeds: List[FeedStatus]

class FeedSetRequest(TypedDict, total=False):
    """`feed.set`: only what is named changes."""

    address: Optional[str]
    format: Union[FeedFormat, None]
    headers: Optional[Dict[str, Any]]
    # Replaces the headers. A value of `"__secret__"` keeps what is stored.
    id: str
    interval_s: Optional[float]
    timeout_s: Optional[float]

class FeedStatus(TypedDict, total=False):
    """A feed with what it has been doing."""

    address: str
    # `http://`, `https://`, `ws://` or `wss://`. Nothing else is fetched.
    bytes: int
    # Size of the last body read, in bytes.
    failures: int
    # Attempts in a row that failed.
    fetches: int
    # Fetches or messages read since the core started.
    format: FeedFormat
    headers: Dict[str, Any]
    # Sent with every request, for an API key. Sealed once stored: read back as `"__secret__"`, and `"__secret__"` written back keeps it.
    id: str
    # A slug: lower case letters, digits and dashes. Never changes.
    interval_s: Optional[float]
    # Seconds between fetches of a polled feed. At least 5; 30 when absent. Not used by a websocket or an event stream, which push.
    kind: str
    # `polled`, `websocket` or `sse`.
    last_change: Optional[str]
    # When what was read last differed from what came before.
    last_error: Optional[str]
    last_fetch: Optional[str]
    # When something was last read, RFC 3339.
    not_modified: int
    # Fetches the server answered `304 Not Modified`.
    paused: bool
    # Stopped by `feed.pause`: nothing is fetched and nothing is written.
    state: FeedState2
    timeout_s: Optional[float]
    # Seconds one fetch may take before it counts as failed. 10 when absent.

class FeedTestRequest(TypedDict, total=False):
    """`feed.test`: fetch once and show what a selection picks. Give `id` for a feed that exists, or `address` (with `format`, `headers` and `timeout_s` if it needs them) for one that does not yet. Nothing is stored and nothing is written."""

    address: Optional[str]
    format: Union[FeedFormat, None]
    fresh: bool
    # Fetch again even when the feed has a document already.
    headers: Dict[str, Any]
    id: Optional[str]
    join: Optional[str]
    limit: Optional[int]
    select: str
    # A path to try. See [`BindingSpec`].
    template: Optional[str]
    timeout_s: Optional[float]

class FeedTestResult(TypedDict, total=False):
    """What `feed.test` found."""

    bytes: int
    format: FeedFormat
    # The format it was read as.
    keys: List[str]
    # The keys at the top of the document.
    paths: List[PathExample]
    # Every path in the document down to a few levels, with `[]` for a list, each with an example value: the paths `select` takes.
    preview: Any
    # The document, with long lists cut to their first few elements and long strings shortened, for a person or an agent to read paths from.
    selected: Any
    # What `select` picked, when one was given.
    took_ms: int
    value: Any
    # What a binding with this selection would write.

class FieldValue(TypedDict, total=False):
    """One field and what it shows now."""

    default: str
    # What it shows when the source's params do not say. For `accent`, `text` and `panel` the station's brand colours come before this.
    fit: Optional[float]
    # The width, in the template's own units, a text holding this field is shrunk to fit inside. Absent for a field that is never shrunk.
    label: str
    # What a form calls it.
    name: str
    # The name in `{{name}}` and in `params.fields`: lower case letters, digits and underscores.
    set: bool
    # Whether the source's params set it, rather than a default.
    type: FieldType
    value: str
    # What is on screen: the source's own value, the brand colour or the default, in that order.

class FileWrite(TypedDict, total=False):
    """One file a setup writes."""

    action: Action
    backup: Optional[str]
    # Where the file was copied before it was changed.
    path: str
    what: str
    # In words: "the godwinmix MCP server", "the godwinmix-design skill".

class Filter(TypedDict, total=False):
    """One filter in an item's chain."""

    enabled: bool
    name: Optional[str]
    params: Any
    type: str
    # The plugin qualified provide id, for example `chroma/filter`.

class FilterIdRequest(TypedDict, total=False):
    """`filter.remove`, and anything else that names one filter."""

    id: str

class FilterListing(TypedDict, total=False):
    filters: List[FilterRecord]

class FilterRecord(TypedDict, total=False):
    """One filter as the core reports it."""

    id: str
    params: Dict[str, Any]
    # The settings in force, as `filter.set` last left them.
    side: str
    source: Optional[str]
    # Absent on a programme filter.
    type: str

class FilterRemoved(TypedDict, total=False):
    removed: str

class FilterReport(TypedDict, total=False):
    """A source filter that had to be copied onto each placement."""

    filter: str
    obs_type: str
    placements: List[str]
    # The items it was copied onto, by their path in the document.
    source: str

class Finding(TypedDict, total=False):
    """One thing the validator found."""

    code: str
    # A stable machine readable code, so a client can filter or translate.
    detail: Any
    # The numbers behind the message, for a client that draws them.
    items: List[Id]
    # The items involved, in the order the message names them.
    message: str
    # One sentence naming the state and the next step.
    scene: Union[Id, None]
    # The scene it is in, when it is about one.
    severity: Severity

class Flush(TypedDict, total=False):
    """`event/flush`: the end of a batch. A client renders here and not before."""

    seq: int
    # The sequence number of the last event in the batch.

class Found(TypedDict, total=False):
    """One thing found on the network."""

    address: str
    # `host:port`, ready to hand to `godwinmix node --core`.
    api: int
    # The bridge version it speaks.
    name: str
    # The instance name, which is the node's name.
    role: str
    # `node` or `core`.

class Fps(TypedDict, total=False):
    """A frame rate as a fraction, so 29.97 is exact."""

    den: int
    num: int

class Frame(TypedDict, total=False):
    """The rectangle an item is fitted into."""

    h: float
    w: float

class FxAssignRequest(TypedDict, total=False):
    """`fx.assign`: the transition a take uses when it names none."""

    scene: Optional[str]
    # The scene this is for. Absent sets the default for every take.
    transition: Optional[str]
    # Any name `program.transitions` lists: a built in one such as `fade`, or an fx item such as `light-leak`. Absent or null clears it.

class FxAssignments(TypedDict, total=False):
    """What `fx.assign` keeps, in the library's `assign.json`."""

    default: Optional[str]
    # Used by a take that names no transition, when its scene has none of its own. `cut` is still a cut whatever this says.
    scenes: Dict[str, Any]
    # By scene name.

class FxEntry(TypedDict, total=False):
    """One item in `fx.list`: the manifest, and what this machine makes of it."""

    blend: FxBlend
    coverage: Optional[float]
    # How much of the picture the clip covers at that frame, 0 to 1. Under about 0.9 the cut may show; the import says so.
    cut_at_measured_ms: Optional[int]
    # The frame the import found most covered, which is where the cut goes unless `cut_at_ms` says otherwise.
    cut_at_ms: Optional[int]
    # When the scenes swap under a clip, in milliseconds from its start. Absent is `cut_at_measured_ms`, then half way.
    dir: str
    # The folder on the mixer's machine.
    duration_ms: int
    # How long it runs. A clip's own length; a matte or a shader's default, which a take may override with `duration_ms`.
    effect: bool
    # Whether `fx.fire` may play it over the programme on its own.
    file: str
    # The media file, inside the folder: a clip, a picture or a `.glsl`.
    invert: bool
    # A matte read white first instead of black first.
    kind: FxKind
    licence: Optional[str]
    # Where it came from and on what terms, as the pack said.
    name: str
    # The slug every method and a take names it by, such as `light-leak`.
    note: Optional[str]
    # Anything an operator should know, in a sentence.
    origin: str
    # `starter` (shipped with the mixer, read only) or `library`.
    preview: str
    # A moving preview: a strip of frames in one JPEG, see `fx.preview`.
    runs: Optional[str]
    # `cpu`, `gpu`, or `fade` for a shader this machine can only run as a dissolve. Absent for a clip or a matte, which always run on the CPU.
    softness: Optional[float]
    # A matte's soft edge, 0 (hard) to 1. 0.1 when absent.
    source: Optional[str]
    title: str
    # What a picker shows.
    transition: bool
    # Whether a take may use it.

class FxFireRequest(TypedDict, total=False):
    """`fx.fire`: play an effect over the programme once."""

    blend: Union[FxBlend, None]
    # A blend for this firing only.
    name: str
    opacity: Optional[float]
    # How strong, 0 to 1. 1 when absent.

class FxFired(TypedDict, total=False):
    """What `fx.fire` answers."""

    duration_ms: int
    # How long it will be on the programme.
    name: str

class FxImportRequest(TypedDict, total=False):
    """`fx.import`: a file, a folder or a zip on the mixer's machine."""

    blend: Union[FxBlend, None]
    # How a clip is put over the picture, when the import should not decide.
    cut_at_ms: Optional[int]
    # Where the scenes swap, when the measured frame is not the one.
    kind: Union[FxKind, None]
    # What it is, when the import should not decide by looking.
    name: Optional[str]
    # The slug to give it. Taken from the file name when absent. Ignored for a folder or a zip, whose items are named after their files.
    path: str
    # An absolute path, or a name in the media library (where `media.upload` puts a file). A folder or a zip imports everything in it it can read.
    replace: bool
    # Write over an item of the same name.

class FxImported(TypedDict, total=False):
    """What `fx.import` answers."""

    imported: List[FxEntry]
    skipped: List[FxSkipped]
    # Files that were not imported, each with why.

class FxList(TypedDict, total=False):
    """What `fx.list` answers."""

    assigned: FxAssignments
    # The transition a take uses when it names none, overall and by scene.
    errors: List[str]
    # Item folders that would not read, each with the reason.
    fx: List[FxEntry]
    gpu: bool
    # Whether GStreamer GL runs here, which decides `runs` for a shader.

class FxListRequest(TypedDict, total=False):
    """`fx.list`."""

    role: Optional[str]
    # `transition` or `effect` to see only those. Absent lists all.

class FxNameRequest(TypedDict, total=False):
    """`fx.get`, `fx.remove` and `fx.preview`: one item by name."""

    name: str

class FxPreview(TypedDict, total=False):
    """What `fx.preview` answers: a strip of frames side by side in one JPEG."""

    duration_ms: int
    # How long the strip takes to play once, in milliseconds.
    frame_height: int
    frame_width: int
    frames: int
    name: str
    url: str
    # `GET` this for the JPEG.

class FxSetRequest(TypedDict, total=False):
    """`fx.set`: change what an item does. Only what is named moves."""

    blend: Union[FxBlend, None]
    cut_at_ms: Optional[int]
    # Where the scenes swap. 0 puts it back to the measured frame.
    duration_ms: Optional[int]
    effect: Optional[bool]
    invert: Optional[bool]
    name: str
    softness: Optional[float]
    title: Optional[str]
    transition: Optional[bool]

class FxSkipped(TypedDict, total=False):
    file: str
    reason: str

class Gallery(TypedDict, total=False):
    """What `plugin.gallery` answers with."""

    marketplaces: List[GalleryMarketplace]
    # The marketplaces read, and how fresh each copy is.
    offline: bool
    # True when a marketplace was due and could not be reached, so what is shown is the copy from before.
    platform: str
    # This machine, as a platform triple: `windows-x86_64`.
    plugins: List[GalleryEntry]
    # Every plugin listed, once each, highest tier first.

class GalleryDuplicateRequest(TypedDict, total=False):
    """`gallery.duplicate`."""

    id: str
    name: Optional[str]
    # The copy's name. Default: the name with "copy" after it.

class GalleryEditRequest(TypedDict, total=False):
    """`gallery.edit`: change what is said about an item, or its field values."""

    description: Optional[str]
    id: str
    name: Optional[str]
    tags: Any
    values: Optional[Dict[str, Any]]
    # Field values to keep with the item; `null` drops one.
    zone: Optional[str]

class GalleryEntry(TypedDict, total=False):
    """One plugin, as a gallery card and its detail view show it."""

    author: str
    bundled: bool
    # It ships with GodwinMix and installs with no download.
    description: str
    downloads: Optional[int]
    featured: bool
    # The index put it in the Featured row.
    fit: str
    # The card's word for that: "Runs here", "Not for Windows".
    fit_detail: str
    # The sentence behind it.
    homepage: str
    icon: str
    # Picture URLs, loaded by the browser from where they are.
    install: str
    # What to pass to `plugin.add` as `source`.
    installed: bool
    installed_version: Optional[str]
    kinds: List[str]
    license: str
    marketplace: str
    media: List[GalleryMedia]
    # Every picture and clip for the detail view's carousel, in order, each with its type. Made from `screenshots` when the index has no `media`.
    name: str
    preview: str
    # The first animation or video, which a card plays on hover. Empty when there is none.
    repository: str
    runs_here: bool
    # Whether it runs on this machine at this mixer's protocol level.
    screenshots: List[str]
    signed: bool
    # Whether that version's assets were signed by the marketplace's CI.
    stars: Optional[int]
    tags: List[str]
    thumbnail: str
    tier: str
    # custom, bronze, silver or gold.
    title: str
    # The human name. The name when the listing has none.
    update: bool
    # Installed, and the listing has a newer version.
    updated: str
    # When it last changed, RFC 3339.
    version: str
    # The newest listed version this mixer can run, else the newest listed.
    versions: List[str]
    # Every version listed, oldest first.

class GalleryExportRequest(TypedDict, total=False):
    """`gallery.export`: items as one zip to carry to another mixer."""

    ids: Any
    # The ids, as a list or one string with commas. Default: every item that was not shipped with the mixer.
    path: Optional[str]
    # Where to write the zip on the mixer. Default: the gallery's `exports` folder.

class GalleryExported(TypedDict, total=False):
    """The answer to `gallery.export`."""

    ids: List[str]
    path: str
    size_bytes: int
    url: str
    # Where a browser downloads it from this mixer.

class GalleryIdRequest(TypedDict, total=False):
    """One item by id: `gallery.remove`."""

    id: str
    # The item's id from `gallery.list`.

class GalleryImportRequest(TypedDict, total=False):
    """`gallery.import`: files made elsewhere, checked one by one."""

    data: Optional[str]
    # The same as base64, with `filename`.
    filename: Optional[str]
    path: Optional[str]
    # A file or a folder on the mixer: a gallery zip, an SVG, an HTML page or a folder or zip with one, an OGraf package, a PNG or WebP, a WebM or MOV. A folder of several of these imports each.
    replace: bool
    # Write over items with the same id.

class GalleryImported(TypedDict, total=False):
    """The answer to `gallery.import`."""

    added: List[GalleryItem]
    refused: List[Refused]

class GalleryItem(TypedDict, total=False):
    """One item, as `gallery.list` describes it."""

    description: str
    fields: List[TemplateField]
    # The fields a template or OGraf graphic has, with their defaults.
    id: str
    # The slug every other gallery method takes: `storm-lower-third`.
    kind: GalleryKind
    made_by: str
    # Who or what saved it, in its own words: `claude-code`, `opencode`.
    moves: bool
    # Whether it moves by itself: a clip, a page, a ticker.
    moving: Optional[str]
    # A file of the item a page plays as its moving preview, served at `/api/v1/gallery/{id}/files/{moving}`: a clip itself, or the item's own `preview.webm`.
    name: str
    origin: Origin
    placed: List[str]
    # The sources on this mixer drawing it now.
    saved: str
    # When it was saved, as RFC 3339, when known.
    tags: List[str]
    transparent: bool
    # Whether the picture under it shows through anywhere.
    uri: Optional[str]
    # The address `source.add` takes for it, when it is one source.
    values: Dict[str, Any]
    # The values this item fills its fields with, over the defaults.
    zone: Zone

class GalleryList(TypedDict, total=False):
    """The answer to `gallery.list`."""

    dir: str
    # The folder saved items live in, on the mixer.
    errors: List[str]
    # Folders that look like items and would not read, and why.
    items: List[GalleryItem]
    total: int
    # How many items match before `limit` cut the list.

class GalleryListRequest(TypedDict, total=False):
    """`gallery.list`."""

    kind: Optional[str]
    # Only this kind: template, image, clip, html, ograf, ticker, text, set.
    limit: Optional[int]
    # At most this many. Default 50.
    query: Optional[str]
    # Words to look for in the name, tags, description and kind: `"lower third"`, `"red news"`, `"background"`.

class GalleryMarketplace(TypedDict, total=False):
    """One marketplace the gallery read."""

    fetched: int
    # When the copy was fetched, seconds since the epoch. 0 when there is none.
    name: str
    problem: Optional[str]
    # Why it was not fetched just now, when it was due.
    source: str
    # What was added: `owner/repo`, a URL or a path.
    title: str

class GalleryMedia(TypedDict, total=False):
    """One picture or clip in a plugin's gallery."""

    type: str
    # `image`, `animation` (a GIF or an animated WebP) or `video`.
    url: str

class GalleryPlaceRequest(TypedDict, total=False):
    """`gallery.place`: add an item to a scene in its zone. Hidden unless `visible`; `gallery.show` takes it on air."""

    camera: Optional[str]
    # For a set: the camera source standing in it. Default: the source on air.
    id: str
    scene: Optional[str]
    # The scene to add it to. Default: the scene on air.
    screen: Optional[str]
    # For a set: what the camera stands in front of, "green", "blue" or "none" (the person cut out with no screen). Default: what the set says, else read off the camera's picture.
    values: Optional[Dict[str, Any]]
    # Field values for this placement, over the item's own.
    visible: Optional[bool]
    # Show it at once. Default false: placed hidden, ready to take.
    zone: Optional[str]
    # Where on the canvas, over the item's own zone: full, lower-third, bug, top, bottom, center, overlay.

class GalleryPlaced(TypedDict, total=False):
    """The answer to `gallery.place`."""

    id: str
    item: Optional[str]
    # The scene item's name, for `gallery.show` and `scene.item.set`.
    new_scene: bool
    # True for a set, which becomes a scene of its own.
    next: str
    scene: str
    source: Optional[str]
    # The source drawing it. For a set, the scene's sources are in `scene`.
    updated: bool
    # True when it was on the scene already, and only its values changed.
    visible: bool

GalleryPreview = TypedDict("GalleryPreview", {
    "caption": "str",
    "encoding": "str",
    "format": "str",
    "from": "str",
    "height": "int",
    "id": "str",
    "image": "str",
    "width": "int",
}, total=False)

class GalleryPreviewRequest(TypedDict, total=False):
    """`gallery.preview`: a picture of an item, drawn on demand."""

    background: Optional[str]
    # What shows through the transparent parts: `checker` (the default), `black`, `white`, or a colour `#rrggbb`.
    id: str
    values: Optional[Dict[str, Any]]
    # Field values to try, over the item's own, without saving them.
    width: Optional[int]
    # Pixels wide, 64 to 1920. Default 960, which is what reading a lower third needs.

class GalleryRequest(TypedDict, total=False):
    """`plugin.gallery`."""

    refresh: bool
    # Fetch every marketplace now, however fresh its copy. Without it a copy younger than ten minutes is read as it is.

class GallerySaveRequest(TypedDict, total=False):
    """`gallery.save`: one call for any kind. Give exactly one of `svg`, `html`, `data`, `file`, `source` or `set`; the kind is worked out from it."""

    data: Optional[str]
    # A picture or a clip as base64, or as a `data:` URI.
    description: Optional[str]
    file: Optional[str]
    # A file or a folder on the mixer's machine: an SVG, a picture, a clip, an HTML page or a folder holding one, an OGraf package, a zip.
    filename: Optional[str]
    # The name `data` had, for its type: `logo.png`, `sting.webm`.
    files: Optional[Dict[str, Any]]
    # More files an HTML page loads, by name: text, or a `data:` URI.
    html: Optional[str]
    # A whole HTML page, with its CSS and script inline. Transparent where the page has no background.
    kind: Optional[str]
    # template, image, clip, html, ograf, ticker, text or set. Usually left out: it is worked out from what you give.
    made_by: Optional[str]
    # Who made it, in a word: `claude-code`, `opencode`, `pi`.
    moves: Optional[bool]
    # Say it moves, or does not, when the gallery would guess wrong.
    name: str
    # What people call it: `"Storm warning lower third"`. The id is made from it.
    replace: bool
    # Write over an item with the same id. Every source drawing it is drawn again.
    set: Union[SetSpec, None]
    # A virtual set: `{"background": ..., "foreground": ..., "settings": {...}}`. Each picture is a gallery id, a media file, a path or a `data:` URI.
    source: Any
    # A ticker or text source as `source.add` takes it: `{"uri": "ticker:", "params": {...}}`.
    svg: Optional[str]
    # A whole SVG document. With `{{fields}}` in it, it is a template; without, a picture.
    tags: Any
    # Words to find it by: `["news", "red"]`, or `"news, red"`.
    transparent: Optional[bool]
    # Say it has transparency, or not, when the gallery would guess wrong.
    values: Optional[Dict[str, Any]]
    # What to fill a template's fields with, by name.
    zone: Optional[str]
    # Where it goes when placed: full (a background), lower-third, bug, top, bottom, center, overlay. Worked out when left out.

class GallerySaved(TypedDict, total=False):
    """The answer to `gallery.save`, `gallery.edit` and `gallery.duplicate`."""

    item: GalleryItem
    next: str
    # What to call next.
    path: str
    # The folder it was written to.
    redrawn: List[str]
    # Sources drawing it that were drawn again.
    warnings: List[str]
    # Things that did not stop the save and are worth fixing.

class GalleryShowRequest(TypedDict, total=False):
    """`gallery.show`: take a placed item on air, or off."""

    id: str
    # The gallery id, the source id or the scene item's name.
    scene: Optional[str]
    # Default: the scene on air.
    visible: Optional[bool]
    # True to show, false to hide. Default true.

class GalleryShown(TypedDict, total=False):
    """The answer to `gallery.show`."""

    item: str
    scene: str
    took: bool
    # For a set: the scene was taken to the programme rather than an item shown.
    visible: bool

class Geometry(TypedDict, total=False):
    """One item's derived box."""

    height: float
    item: Id
    opacity: float
    # The item's own opacity multiplied by every group's above it.
    path: str
    # The names from the top item down, so a message can say `corner / pulpit` rather than an id.
    source: Optional[str]
    # Present for an item whose content is a source.
    source_height: float
    source_width: float
    # The canvas, which is what the document knows about a source's own size until the mixer says otherwise. Named so a client that does know can tell the two apart.
    width: float
    x: float
    y: float

class GoLiveRequest(TypedDict, total=False):
    """`program.golive`: add the page, add the destination, take the page."""

    id: Optional[str]
    # Source id. Derived from the host when omitted.
    rtmp: Optional[str]
    # Where to send the programme. Added as an output unless one already sends there. Omit to leave the outputs alone.
    superimpose: Optional[str]
    # "auto" (the default) or "off". See `source.add`.
    url: str
    # The page to put on air. Plain http(s); `web+` is added here.

class GoLiveResult(TypedDict, total=False):
    """What `program.golive` answers with."""

    output: Optional[str]
    # The output that was created or reused, if one was asked for.
    source: str
    # The source that was created or reused.
    state: SourceState
    # Where the source is now. It goes to programme as soon as it is live.

class GovernorStatus(TypedDict, total=False):
    """`governor.status`."""

    calibrated_at: Optional[int]
    # Unix seconds of the calibration in use; absent before the first.
    calibrating: bool
    # True while a calibration is running.
    cpu: CpuUse
    devices: List[DeviceUse]
    egress_kbps: int
    fingerprint: Optional[str]
    # The key the calibration is stored under.
    ingress_kbps: int
    # What arrives: every channel stream and every direct show's input, as last counted. Zero on a core with no station.
    shed: List[ShedNote]

class GpuDevice(TypedDict, total=False):
    """One GPU: what it is, its newest reading and the ones before it."""

    channels: List[str]
    # The shows and channels whose conversion runs on this card, by id. Filled by a station; empty from a core on its own.
    driver: Optional[str]
    history: List[GpuSample]
    # One a second, oldest first, the last two minutes at most.
    index: int
    name: str
    # `NVIDIA GeForce RTX 3060`.
    now: GpuSample

GpuMove = TypedDict("GpuMove", {
    "from": "Optional[int]",
    "id": "str",
    "to": "int",
}, total=False)

class GpuRebalance(TypedDict, total=False):
    """`gpu.rebalance`'s answer."""

    dry_run: bool
    gpus: List[int]
    # The cards placed on, by CUDA device index.
    kept: int
    # How many were placed and stay where they are.
    moved: List[GpuMove]
    # Each one whose card changes, or would. A move restarts its encode, so its HLS output starts a new segment.

class GpuRebalanceRequest(TypedDict, total=False):
    """`gpu.rebalance`."""

    dry_run: bool
    # True: answer where each would go, and move nothing.
    only: Optional[List[str]]
    # Only these shows or channels, by id. Left out: every one placed by `auto`.

class GpuSample(TypedDict, total=False):
    """One reading of one GPU. A number the driver would not give is left out."""

    at_ms: int
    # Unix milliseconds.
    decoder_pct: Optional[int]
    # NVDEC, percent.
    encoder_fps: Optional[int]
    # The sessions' average frame rate.
    encoder_pct: Optional[int]
    # NVENC, percent.
    encoder_sessions: Optional[int]
    # Open NVENC sessions, every process on the machine.
    fan_pct: Optional[int]
    gpu_pct: Optional[int]
    # The 3D and compute engines, percent of the last sample period.
    graphics_mhz: Optional[int]
    memory_mhz: Optional[int]
    memory_total_mib: Optional[int]
    memory_used_mib: Optional[int]
    power_limit_w: Optional[float]
    power_w: Optional[float]
    temperature_c: Optional[int]
    video_mhz: Optional[int]

class GpuStatus(TypedDict, total=False):
    """`gpu.status`'s answer."""

    every_ms: int
    # How often a reading is taken while someone asks.
    gpus: List[GpuDevice]
    note: Optional[str]
    # Why there are no GPUs, or what is missing, in one sentence.
    source: str
    # `nvml`, `nvidia-smi`, or `none`.

class GpuStatusRequest(TypedDict, total=False):
    """`gpu.status`."""

    since_ms: Optional[int]
    # Only the history after this time, unix milliseconds: what a client that already holds the rest asks for. Left out, the whole history.

class GraphicListing(TypedDict, total=False):
    """`scene.graphic.list`."""

    graphics: List[GraphicType]

class GraphicType(TypedDict, total=False):
    """One graphic this core can place, as the catalogue has it."""

    designer: Any
    # The `[provides.designer]` block, when the plugin wrote one: the icon for the add gallery, the UI schema, the default frame and the gizmos.
    manifest: str
    # The OGraf manifest's path inside the plugin, so a client can fetch it.
    ograf: Ograf
    plugin: str
    provide: str
    type_id: str
    # The plugin qualified id an item's `content.graphic` names, `ograf/lower-third`.

class GroupSourcesRequest(TypedDict, total=False):
    """`source.group`."""

    name: Optional[str]
    # The tray folder to put them in. Null takes them out of the one they are in.
    sources: List[str]

class GuestList(TypedDict, total=False):
    """What `guest.invite.list` answers, and the payload of `event/guest.changed`."""

    guests: List[Invite]
    max_guests: int
    # The most guests this show takes at once.
    talkback: TalkbackState

class HeadendChannel(TypedDict, total=False):
    """One channel."""

    custom: Union[TranscodeProfile, None]
    # The conversion, when `profile` is `custom`. A Flussonic `transcoder` line is imported as one of these.
    enabled: bool
    # False: kept, and its show stopped.
    gpu: Optional[int]
    # The NVIDIA GPU its conversion runs on, a CUDA device index (0 is the first card). Left out: placed on the card with the least work when it starts, and kept there while it runs. A Flussonic `deviceid` is read into it when the import takes the file's numbers as written.
    hls: ChannelHls
    input: ChannelInput
    name: str
    # The channel's public name: letters, digits, `-`, `_` and `.`, up to 64. It is the path every player and gateway uses, `/<name>/index.m3u8`, so it never changes once viewers have it. The show's id is made from it.
    origin: Optional[str]
    # Where it came from: `added here`, `import of <source>`, or `<file>, edited here`. Set by the station; ignored when sent.
    outputs: List[ChannelOutput]
    profile: str
    # A profile's id from `headend.channel.list` (`copy` passes the input through as it comes), or `custom` with `custom` set.
    title: Optional[str]
    # What the screen and the show list call it. Left out: the name.
    video_overrides: Union[VideoWant, None]
    # This channel's own picture settings, over its profile's: each field set here replaces the profile's on every rendition, and the rest come from the profile. For what one channel needs and its profile should not say: `aspect` for a broadcaster that flags its picture wrong, `deinterlace`, `fit`. Left out: the profile as it is.

class HeadendEncoder(TypedDict, total=False):
    """An encoder this machine has, for the profile editor's choice."""

    codec: str
    # `h264`, `h265`.
    id: str
    # The catalogue's id, `h264-nvidia`, `x264`.
    on: str
    # `gpu` or `cpu`.

class HeadendExport(TypedDict, total=False):
    """`headend.export`: the channels kept here in Flussonic's config language."""

    notes: List[str]
    # What the text cannot say, one line each: a profile setting Flussonic has no word for.
    text: str

class HeadendImportReport(TypedDict, total=False):
    """`headend.import`'s answer: the report, then what was made."""

    converted: int
    copied: int
    disabled: int
    dry_run: bool
    following: Optional[str]
    # The Flussonic config this station follows, when it follows one. A channel made by an import is kept by the station, not in that file, and the file's own streams are not touched.
    notes: List[ImportNote]
    shows: ShowAddManyResult
    # `show.add_many`'s answer for these shows: on a dry run what would be made, what it costs and what would be refused; otherwise what was.
    source: str
    # `pasted text`, or the path that was read.
    streams: List[ImportedStream]

class HeadendImportRequest(TypedDict, total=False):
    """`headend.import`. One of `text` and `path`."""

    deinterlace: Union[DeinterlaceMode, None]
    # What a `transcoder deinterlace=false`, or a line with no `deinterlace`, means. Left out: `[headend] flussonic_deinterlace`, which is `auto` unless set.
    deviceid: Union[DeviceIdMode, None]
    # What a `transcoder deviceid=N` means. Left out: `[headend] flussonic_deviceid`, which is `spread` unless set.
    dry_run: Optional[bool]
    # Left out: true. Read the config, price its shows and make nothing. False makes them.
    path: Optional[str]
    # Or a file on the station's machine, such as `/etc/flussonic/flussonic.conf`, read by the station.
    text: Optional[str]
    # The config's text, as pasted.

class HeadendSetup(TypedDict, total=False):
    """`headend.channel.list`."""

    channels: List[ChannelEntry]
    # Every channel: the ones kept here, then the followed file's.
    encoders: List[HeadendEncoder]
    # The video encoders the planner may pick, GPU ones first.
    following: Optional[str]
    # The Flussonic config this station follows, when it follows one.
    gpus: List[int]
    # The NVIDIA GPUs a channel may be put on, by CUDA device index. Empty on a machine with none.
    profiles: List[TranscodeProfile]
    # The built in profiles, then the ones saved here.

class HeadendStatus(TypedDict, total=False):
    """`headend.status`: whether this station runs in headend mode."""

    file: Optional[str]
    # The file it follows.
    following: bool
    # True while the station follows a Flussonic config (`godwinmix headend --flussonic FILE`).
    listeners: List[str]
    # Where Flussonic's URLs and API answer, `address:port`.
    log: Optional[str]
    # The Flussonic style log, when one is written.
    note: str
    # What a reader of this answer can do next, in one sentence.
    shows: int
    # Of those, the ones running as a show.
    streams: int
    # Streams in the file as last read.

class Header(TypedDict, total=False):
    """Everything in the document that is not a scene or an item: the name, the canvas, the collection's parameters, the transitions it carries, the assets and the source labels. It is not a record and it has no id, so it cannot be diffed the way the tree is. It is carried whole, because it is small and because the alternative is that a command touching only the header produces an empty patch and is thrown away by `edit`, which is exactly what used to happen to `scene.params.set`, `source.set` and `source.group`: all three answered with the change and none of them kept it."""

    assets: Dict[str, Any]
    canvas: Canvas
    name: str
    params: Any
    sources: Dict[str, Any]
    transitions: List[Transition2]

class HeaderChange(TypedDict, total=False):
    """The header as it was and as it is."""

    after: Header
    before: Header

class Health(TypedDict, total=False):
    """A show's health."""

    alarms: List[Alarm]
    # Every alarm that holds now, oldest first.
    state: HealthState

class HealthEvent(TypedDict, total=False):
    """`event/health`, from a show that composites, about itself. The station sends it on to clients as `event/show.health` with the show's id."""

    health: Health

class HistoryRequest(TypedDict, total=False):
    """`program.history`."""

    limit: Optional[int]
    # How many takes to return, newest first. At most 100.

class HistoryRequest2(TypedDict, total=False):
    """`scene.undo` and `scene.redo`."""

    force: bool
    # Go ahead even where somebody else changed the same item after you, putting your version back over theirs. Without it such a step is refused with who changed what in `data.conflicts`, and stays on your stack.

class HistoryStep(TypedDict, total=False):
    """`scene.undo` and `scene.redo`."""

    patch: Patch
    redo: int
    undo: int
    # How many steps are still on each of your stacks, so a UI greys out a button.

class HlsOutputParams(TypedDict, total=False):
    """An `hls://` output's params, as an `hls/output` takes them."""

    access: Optional[str]
    # `keyed` (the default) or `open`: whether a player needs the viewer key.
    low_latency: Optional[bool]
    # true: parts of 333 ms.
    open_public: Optional[bool]
    # With `access = "open"`, answer players outside loopback and the private networks too.
    part_ms: Optional[int]
    # LL-HLS part, 0 for none.
    segment_ms: Optional[int]
    # 500 to 10000, default 2000.
    segments: Optional[str]
    # `cmaf` (the default), `ts` or `both`: which segments are made.
    viewer_key: Optional[str]
    # 16 characters or more.
    window: Optional[int]
    # Seconds kept, default 30.

class IdRequest(TypedDict, total=False):
    """An id on its own: `source.get`, `source.remove`, `output.remove`, `output.reconnect`, `media.remove`."""

    id: str

class ImportNote(TypedDict, total=False):
    """A line the import read and does not act on, or acts on differently."""

    kind: str
    # `ignored`: nothing in GodwinMix uses it. `not_carried`: understood, and GodwinMix does something else, which `what` says.
    line: int
    # 0 when the note is about the whole config.
    scope: str
    # `global`, or `stream NAME`.
    what: str

class ImportObsRequest(TypedDict, total=False):
    add_sources: bool
    # Add the sources the scenes draw, each through `source.add`. Left out, only the scenes are added and the answer carries a `[[sources]]` block in `config_toml` instead.
    content: Optional[str]
    # The collection JSON itself, as text: what a page reads from the file the person picked. Give this or `path`.
    path: Optional[str]
    # The collection JSON exported from OBS (Scene Collection, Export), as a path on the machine the core is running on. Give this or `content`.

class ImportReport(TypedDict, total=False):
    config_toml: Optional[str]
    # The `[[sources]]` block for a config file. Only for an import that did not add the sources itself, which is what the command line wants.
    filters_added: Optional[List[str]]
    # With `add_sources`: the sound filters put on the added sources, by id. A sound filter stays on its source, as in OBS; one the mixer refused is in `skipped` with its reason.
    filters_duplicated: List[FilterReport]
    # OBS attaches a filter to a source, so a camera keyed in one scene is keyed in all of them. Here filters belong to the item, so a source filter is copied onto each placement and each copy is named here. This is the one thing an import changes the meaning of, so it is reported rather than left for somebody to find on air.
    items: int
    scenes: List[str]
    # The scenes that were added, by the names they ended up with.
    skipped: List[str]
    # What could not be brought across, and why, one line each.
    source_report: List[SourceReport]
    # Every OBS source and what became of it: carried across, needing a plugin that is not installed, or skipped with the reason.
    sources: List[str]
    # The sources the collection needs, by id. Without `add_sources` they have to be added separately.
    sources_added: Optional[List[str]]
    # With `add_sources`: the sources added to the mixer, by id.
    sources_not_added: Optional[List[SourceNotAdded]]
    # With `add_sources`: the sources that were not added, each with why.

class ImportRequest(TypedDict, total=False):
    dry_run: Optional[bool]
    # Answer with what would change and change nothing. True unless false is sent.
    file: Any
    # The project: the object `project.export` answered with, or its text.
    machine: bool
    # Also write the file's machine settings: addresses, folders, hardware.
    mode: Mode

class ImportRequest2(TypedDict, total=False):
    """`scene.import`."""

    path: str
    # The bundle: a `.zip` or the directory it unpacks to, as a path on the machine the core is running on.

class ImportedReport(TypedDict, total=False):
    """What `scene.import` answers with."""

    assets_at: Optional[str]
    # Where the assets were written.
    bundle: Bundle
    # What the bundle said about itself.
    items: int
    missing_plugins: List[str]
    # Plugins the collection needs that this core has not got. The scenes still came across; those items will draw nothing until it does.
    relink: List[Relink]
    # Assets that did not come across, with the items that draw them. Empty when everything landed.
    scenes: List[str]
    # The scenes that were added, by the names they ended up with.

class ImportedStream(TypedDict, total=False):
    """One `stream` of the config, as the show it becomes."""

    copy: bool
    # No `transcoder`: the input is served as it comes.
    disabled: bool
    # `disabled true`: the show is made and stopped.
    input: Any
    # The show's input, as `show.add` takes it, with any password in an address shown as `***`.
    name: str
    # Flussonic's name, the show's name when it is made.
    outputs: List[Any]
    # The show's outputs: the HLS output with its params and rendition, then one per `push`.
    title: Optional[str]

class InputSpec(TypedDict, total=False):
    """What a show without compositing takes in. A show that composites makes its input its one source."""

    backup: Union[BackupInput, None]
    # Switched to when the input stalls, and back when it returns.
    params: Optional[Dict[str, Any]]
    # Per transport: `interface` for multicast, `latency` for SRT, `passphrase`. Passed to the host as given.
    program: Optional[int]
    # The MPEG-TS program of a feed that carries several. Left out: the first.
    uri: str
    # `udp://@239.1.1.1:5000`, `srt://...`, `rtmp://host/app/key`, `rtsp://...`, `https://.../x.m3u8`, `file:///clip.ts`, `rist://...`, or a channel's stream, `channel:<app>/<stream>`.

class InputStats(TypedDict, total=False):
    """What the input is doing, as the host last counted it."""

    audio_channels: int
    audio_codec: Optional[str]
    audio_peak_db: Optional[float]
    # The first sound track's peak in dBFS over a short burst, measured about once a second while the show's alarms are on or its picture is asked for; -120 is digital silence. Left out while unmeasured.
    cc_errors: int
    fps: float
    height: int
    kbps: int
    keyframe_ms: Optional[int]
    # Between the last two keyframes.
    last_frame_ms: Optional[int]
    # Since the last frame arrived.
    packets_lost: int
    video_codec: Optional[str]
    width: int

class InstanceRecord(TypedDict, total=False):
    """One running instance and its cost."""

    buffers_dropped: int
    cpu_percent: Optional[float]
    instance: str
    media_latency_ms: Optional[int]
    pid: Optional[int]
    plugin: str
    # The plugin it belongs to. Carried on the instance as well as on the plugin, because `plugin.stats` is a flat list and a caller holding one row should not have to go back for the name.
    provide: str
    restarts: int
    rss_bytes: Optional[int]
    state: str

class Invite(TypedDict, total=False):
    """One invite, without its key."""

    bus: str
    # The mix minus bus the guest hears, `guest-<id>`: the programme without the guest, with talkback added while it is held.
    created: str
    # When it was made, RFC 3339.
    expires: str
    # When it stops letting the guest in, RFC 3339. The guest is let go then.
    id: str
    # A slug, made from the name unless one was given.
    name: str
    # What the guest is called on screen and in the desk.
    source: str
    # The mixer source the guest's camera is, `guest-<id>`. It exists from the guest's first offer until the invite goes.
    state: GuestState
    talkback: bool
    # Whether talkback is held into this guest's return now.

class InviteCreateRequest(TypedDict, total=False):
    """`guest.invite.create`."""

    base: Optional[str]
    # The address the link starts with, such as `https://studio.example.com`, for a mixer reached through a name or a tunnel. Left out, the first https address of this machine that is not loopback.
    expires_in_secs: Optional[int]
    # How long the invite lasts, in seconds. One day when left out; at most thirty days.
    id: Optional[str]
    # A slug for the invite. Made from the name when left out.
    name: str
    # The guest's name, as it should appear on screen. 1 to 64 characters.

class InviteCreated(TypedDict, total=False):
    """What `guest.invite.create` answers."""

    id: str
    invite: Invite
    link: str
    # The `/join/` page with the guest's id and key in the fragment, which a browser never sends to a server.
    note: Optional[str]
    # Set when no guest on another device could open the link as it stands, with what to change.
    qr_svg: str
    # The link as a QR code, an SVG document a page can show as it is.

class InviteIdRequest(TypedDict, total=False):
    """`guest.invite.revoke` and `guest.invite.link`."""

    id: str

class InviteLink(TypedDict, total=False):
    """The link to send a guest, and the same as a QR code."""

    id: str
    link: str
    # The `/join/` page with the guest's id and key in the fragment, which a browser never sends to a server.
    note: Optional[str]
    # Set when no guest on another device could open the link as it stands, with what to change.
    qr_svg: str
    # The link as a QR code, an SVG document a page can show as it is.

class InviteRevoked(TypedDict, total=False):
    """What `guest.invite.revoke` answers."""

    revoked: Invite

class ItemFilterRequest(TypedDict, total=False):
    """`scene.item.filter.set` and `remove`."""

    draft: Optional[str]
    enabled: Optional[bool]
    # Turn a filter off without taking it out.
    filter: str
    # The filter's name, or its position in the item's chain from 0.
    item: str
    params: Dict[str, Any]
    scene: str

class ItemProps(TypedDict, total=False):
    """An item's props, which is an `Item` with the children lifted out into their own records."""

    audio: Audio
    bind: Dict[str, Any]
    blend: Blend
    content: FlatContent
    crop: Crop
    enter: Union[ItemTransition, None]
    exit: Union[ItemTransition, None]
    filters: List[Filter]
    locked: bool
    name: Optional[str]
    opacity: float
    transform: Transform
    visible: bool

class ItemRequest(TypedDict, total=False):
    """Anything that names one item."""

    draft: Optional[str]
    item: str
    # The item's name or its id.
    scene: str

class ItemSchemaRequest(TypedDict, total=False):
    """`scene.item.schema`."""

    type: str
    # The item type: a graphic id like `ograf/lower-third`, or a plugin provide like `camera/source`.

class ItemTransition(TypedDict, total=False):
    """One way on or off the canvas for one item."""

    duration_ms: int
    # How long it takes, in milliseconds. 300 by default, ten seconds at most.
    easing: Optional[str]
    # linear, ease-in, ease-out or ease-in-out (the default).
    edge: Union[ItemEdge, None]
    # For slide and wipe, the canvas edge it comes in from or goes out to: left (the default), right, top or bottom.
    on_take: bool
    # Also play it when a scene holding this item is taken, in place of the scene's own transition for this item.
    type: ItemTransitionKind
    # cut, fade, slide, zoom, wipe or hold. `hold` keeps the item as it is for `duration_ms` and then takes it away, for a graphic whose own animation is its way out.

class ItemsRequest(TypedDict, total=False):
    """`scene.item.align`, `distribute`, `fit_to_canvas`, `cover_canvas`, `arrange_grid`, `match_size`, `group`."""

    axis: Optional[str]
    # `distribute`: horizontal or vertical.
    cols: Optional[int]
    # `arrange_grid`: how many columns.
    draft: Optional[str]
    duration_ms: Optional[int]
    easing: Optional[str]
    edge: Optional[str]
    # `align`: left, right, top, bottom, center-x, center-y.
    items: List[str]
    # Item names or ids.
    name: Optional[str]
    # `group`: what to call the group.
    scene: str
    seq: Optional[int]
    # A client's own sequence number, echoed on the patch. See `SetItemRequest::seq`.
    to: Optional[str]
    # `match_size`: the item to match.

class KeyAdded(TypedDict, total=False):
    """What `channel.key.add` answers."""

    key: NewKey

class KeyColor(TypedDict, total=False):
    color: str
    # "#rrggbb".
    found: str
    # "point" for the colour at a point, "green" or "blue" for a screen.
    share: Optional[float]
    # For a screen, the share of the picture it covers, 0 to 1.

class KeyColorRequest(TypedDict, total=False):
    id: str
    # The source id.
    screen: Optional[str]
    # "green" or "blue" to look for that screen only. Either when left out.
    x: Optional[float]
    # 0 to 1 across the source's picture. With `y`, the colour there.
    y: Optional[float]
    # 0 to 1 down the source's picture.

class KeyListing(TypedDict, total=False):
    """The keys on air, bottom first."""

    keys: List[KeyRecord]

class KeyRecord(TypedDict, total=False):
    id: str
    name: str

class KeyRevealed(TypedDict, total=False):
    """What `channel.key.reveal` answers: the key itself, and nothing a list would carry."""

    secret: str

class KeySetRequest(TypedDict, total=False):
    """`program.key.set`."""

    on: bool
    # True to put it on air, false to take it off.
    scene: str
    # The scene to put on air as a key, or take off, by name or by id.
    transition: Union[Transition, None]
    # How the key comes and goes: a name or {type, duration_ms, params}, as in `program.take`. A fade of 300 ms when absent; `"cut"` for none.

class LadderRef(TypedDict, total=False):
    """A custom ladder."""

    ladder: List[RenditionRequest]

class Layout(TypedDict, total=False):
    """A scene's geometry, for copying onto another one."""

    canvas: Canvas
    items: List[LayoutItem]
    scene: str
    # The scene it came from, for a message.

class LayoutClipboardRequest(TypedDict, total=False):
    """`scene.layout.copy` and `paste`."""

    layout: Any
    # What `scene.layout.copy` answered with.
    match: Optional[str]
    # `name` matches item names first and falls back to slot order; `order` uses slot order alone.
    scene: str

class LayoutInfo(TypedDict, total=False):
    description: str
    # What the layout calls its own scene, which is the nearest thing it has to a description.
    name: str
    params: Any
    # The whole JSON Schema, so a client renders an inspector from it.
    sources: List[str]
    # The parameters that take a source id, in the order sources are poured into them.

class LayoutItem(TypedDict, total=False):
    """One item's geometry: everything about where it sits and nothing about what it shows."""

    crop: Crop
    name: Optional[str]
    opacity: float
    transform: Transform
    visible: bool

class LayoutListing(TypedDict, total=False):
    layouts: List[LayoutInfo]

class Limits(TypedDict, total=False):
    """The ceilings a client should plan against rather than discover by being refused."""

    event_queue: int
    # How many events the bus holds before a slow client is told to resync.
    max_call_secs: int
    # Longest any method blocks before it answers. The tightest client default in the wild, so nothing here can time out a client that used its own.
    max_gain: float
    # Loudest a fader can be asked for. Out of range is clamped to this rather than refused.
    max_idempotency_key_bytes: int
    # Longest `idempotency_key` accepted, in bytes.
    max_upload_bytes: int
    # Largest upload the media endpoint accepts, in bytes.

class Listener(TypedDict, total=False):
    """One listener a channel needs, and whether it is open now."""

    because: List[str]
    # The channels it is open for. Empty when nothing needs it.
    last_port: Optional[int]
    # The last port of a range, for WebRTC media.
    loopback: bool
    # Bound to 127.0.0.1 only, so nothing off this machine reaches it.
    open: bool
    port: int
    problem: Optional[str]
    # Why it is not open although a channel wants it, and what to do.
    protocol: str
    # `rtmp`, `rtmps`, `srt`, `whip`, `webrtc` (the media ports WHIP sessions use) or `relay` (the RTMP port on the loopback alone, for the mixer's own sources, while no channel has RTMP on).
    transport: str
    # `tcp` or `udp`.

class LoadRequest(TypedDict, total=False):
    """`prompter.load`: put a script on the prompter, paused at the top."""

    id: str
    play: bool
    # Start playing at once.

class LogGstRequest(TypedDict, total=False):
    """`log.gst`."""

    categories: str
    # `GST_DEBUG` spelling: `rtmp2src:6,rtpjitterbuffer:5`.
    duration_secs: int
    # How long before it goes back down. A minute by default, which is long enough to reproduce a fault and short enough that a forgotten firehose stops on its own.
    instance: Optional[str]

class LogGstResult(TypedDict, total=False):
    """What `log.gst` answers with."""

    categories: List[str]
    # The categories actually raised, which is what the caller asked for with anything GStreamer does not know dropped.
    duration_secs: int

class LogSetRequest(TypedDict, total=False):
    """`log.set`. Name an instance or a target, not both."""

    instance: Optional[str]
    # A plugin instance: a source or an output id. Its lines carry the id, so raising this one raises only that camera.
    level: str
    # `off`, `error`, `warn`, `info`, `debug`, `trace`, or `default` to stop overriding this one.
    target: Optional[str]
    # A module path prefix such as `godwinmix::mixer`. The longest match wins, so a more specific override still beats a broader one.

class LookRequest(TypedDict, total=False):
    """`prompter.set`: change how the text looks. Only what is named changes."""

    cue: Optional[float]
    # Where the cue line sits, 0.1 to 0.9 of the height from the top.
    line_chars: Optional[int]
    # Characters a row holds, 12 to 80. Fewer is bigger.
    margin: Optional[float]
    # Percent of the width left on each side, 0 to 30.
    mirror: Optional[bool]

class LutEntry(TypedDict, total=False):
    """One LUT the library has."""

    about: str
    # For a built in, what it is for.
    group: str
    # `camera` for a log to Rec.709 conversion, `look` for a built in grade, `imported` for one brought in with `lut.import`.
    name: str
    # The slug a filter names it by: `lut = "teal-orange"`.
    size: int
    # Points a side of its cube, or the length of a 1D table.
    title: str

class LutImportRequest(TypedDict, total=False):
    """`lut.import`: a file on the mixer's machine."""

    name: Optional[str]
    # The slug to keep it under. Taken from the file name when absent.
    path: str
    # An absolute path, or a name in the media library (where `media.upload` puts a file): a `.cube`, a `.3dl` or a `.png`.
    title: Optional[str]
    # What the UI calls it. The file's own title, or its name, when absent.

class LutImported(TypedDict, total=False):
    lut: LutEntry

class LutList(TypedDict, total=False):
    errors: List[str]
    # Files in the library that would not read, each with the reason.
    formats: List[str]
    # What `lut.import` reads.
    luts: List[LutEntry]
    presets: List[LutPreset]

class LutListRequest(TypedDict, total=False):
    """`lut.list`."""

    group: Optional[str]
    # `camera`, `look` or `imported` to see only those.

class LutNameRequest(TypedDict, total=False):
    """`lut.remove` and `lut.preset.remove`."""

    name: str

class LutPreset(TypedDict, total=False):
    """A saved look: a LUT, how much of it, and a colour correction before it. Anything left out is the filter's default."""

    amount: Optional[float]
    # 0 to 1.
    brightness: Optional[float]
    # -1 to 1.
    contrast: Optional[float]
    # -4 to 4.
    gamma: Optional[float]
    # -3 to 3.
    hue_shift: Optional[float]
    # -180 to 180.
    lut: Optional[str]
    # The LUT, by name.
    name: str
    # A slug, made from what is given: "Church Warm" is kept as `church-warm`.
    saturation: Optional[float]
    # -1 to 5.
    tint: Optional[float]
    # -1 greener to 1 more magenta.
    title: str
    warmth: Optional[float]
    # -1 cooler to 1 warmer.

class LutPreview(TypedDict, total=False):
    image: str
    # A JPEG as a data URL, ready for an `<img src>`.
    kind: str
    # `lut` or `preset`.
    name: str
    # The LUT or preset name.

class LutPreviewRequest(TypedDict, total=False):
    """`lut.preview`: small pictures of looks, on a source or on a test card."""

    amount: Optional[float]
    # The amount each LUT is shown at, 0 to 1. 1 when absent.
    luts: Optional[List[str]]
    # LUT names. Every LUT in the library when absent.
    presets: List[str]
    # Preset names, previewed after the LUTs.
    source: Optional[str]
    # The source to show them on. A test card of skin, sky, foliage and greys when absent or when the source has no picture yet.
    width: Optional[int]
    # Width of each picture in pixels, 64 to 640. 240 when absent.

class LutPreviews(TypedDict, total=False):
    log_like: Optional[bool]
    # For a source, whether its picture looks like a log recording (flat, grey, no deep blacks). The camera conversions are for those only: on a normal camera they push skin bright and red.
    original: str
    # The picture with no look, to compare against.
    previews: List[LutPreview]
    source: Optional[str]
    # The source the pictures show, or absent for the test card.

class MachineStatus(TypedDict, total=False):
    """`machine.status`'s answer: the box, not one process."""

    cores: int
    cpu_pct: Optional[float]
    # Every process on the machine, percent of all cores, over the last second. Left out until two readings have been taken.
    host_name: str
    load_average: Optional[List[float]]
    # One, five and fifteen minutes, where the system keeps them.
    memory_available_mib: Optional[int]
    memory_total_mib: Optional[int]
    process_uptime_secs: int
    # Since this process started.
    uptime_secs: Optional[int]
    # Since the machine booted.

class MarkRequest(TypedDict, total=False):
    """`replay.mark`. With `point` it sets an in or an out point; with `seconds` alone it makes a whole event of the last that many seconds."""

    angle: Optional[str]
    # The angle it was seen on, which playback starts from.
    name: Optional[str]
    # A name for the event. Its id when left out.
    point: Union[MarkPoint, None]
    seconds: Optional[float]
    # For an in point, how many seconds before now it goes. For a whole event, how long it is. 0 is now.

class MarkRequest2(TypedDict, total=False):
    """`scene.history.mark`."""

    label: Optional[str]
    # What to call the group of changes that follows. Omit it to end the group, so the next change is its own undo step.

class Marker(TypedDict, total=False):
    """A place in a script a person can jump to: a line that starts with `#`."""

    name: str
    # The words after the `#`, or `marker <n>` for a bare `#`.
    row: int
    # The row it starts on.

class MasterConfig(TypedDict, total=False):
    """A master fader and mute."""

    gain: float
    # 0.0 silent, 1.0 unity, up to 10.0.
    muted: bool

class MasterSetRequest(TypedDict, total=False):
    """`audio.master.set`. Only what is named moves."""

    gain: Optional[float]
    muted: Optional[bool]

class MatchSource(TypedDict, total=False):
    """A rendition that follows a larger source's size, up to a limit."""

    bitrate_kbps: Optional[int]
    # The bitrate at `max_height`. Left out, the rendition's own bitrate grown by the picture's area, so 1500 kbit/s at 720p is 3375 at 1080p.
    max_height: int
    # The tallest picture made, such as 1080.

class MediaCount(TypedDict, total=False):
    """One tag and how many files have it."""

    count: int
    name: str

class MediaFolderAddRequest(TypedDict, total=False):
    """`media.folder.add`: make a folder, and any above it that are missing."""

    name: str
    # `Sermons`, or `Sermons/2026` to make one inside another.

class MediaFolderCount(TypedDict, total=False):
    """One folder, as `media.folder.list` answers."""

    files: int
    # Files right in it.
    path: str
    # `Sermons/2026`.
    total: int
    # Files anywhere under it, its own included.

class MediaFolderMoveRequest(TypedDict, total=False):
    """`media.folder.move`: rename a folder, move it into another, or both."""

    force: bool
    # Move it even while a file in it is on programme.
    into: Optional[str]
    # The folder to put it in, `""` for the top. Left out, it stays where it is.
    name: str
    # The folder as it is now: `Sermons/2026`.
    to: Optional[str]
    # Its new name. Left out, it keeps its name.

class MediaFolderRemoveRequest(TypedDict, total=False):
    """`media.folder.remove`: what happens to what is inside is asked for, never assumed. No media file is ever deleted."""

    contents: Optional[str]
    # `up` moves its files and folders into the folder above it; `top` moves them to the top of the library.
    force: bool
    # Remove it even while a file in it is on programme.
    name: str

class MediaFolders(TypedDict, total=False):
    """The answer to `media.folder.list`."""

    folders: List[MediaFolderCount]
    # Every folder, sorted by path, empty ones included.
    tags: List[MediaCount]
    # Every tag in use, the most used first.

class MediaItem(TypedDict, total=False):
    audio_codec: Optional[str]
    conversion: Union[ConversionState, None]
    # Where a conversion of this file stands, None when none was asked for in this process's lifetime.
    converted_path: Optional[str]
    duration_ms: Optional[int]
    # None when the file could not be inspected; it is still listed, because an operator would rather see a clip they cannot read the length of than wonder why it is missing.
    faststart: Optional[bool]
    # The converted copy's absolute path when one exists on disk. This is what "add as source" should prefer over `path`. Whether the moov atom comes first (a player can start before the whole file arrives). None for a non-ISO container, never a reason to convert on its own. See `convert::moov_first`.
    folder: Optional[str]
    # The folder it is in, `Sermons/2026`, absent at the top of the library. See `media_org`.
    has_audio: bool
    has_video: bool
    height: Optional[int]
    name: str
    # Name shown in the UI, relative to the library root.
    path: str
    # Absolute path, which is what gets handed back to the ad break API.
    reasons: List[str]
    # Why it is not, in words an operator can act on. Empty when it is.
    size_bytes: int
    tags: List[str]
    # Its tags, in the case each was first typed. Kept in `.godwinmix-media.json` beside the files.
    video_codec: Optional[str]
    # Short codec name of the first video stream ("h264", "vp9"), None when there is no video or it could not be inspected.
    web_safe: bool
    # True when the file needs no conversion to play in a browser: H.264 plus AAC (or no audio) in an MP4. See `convert::web_safety`.
    width: Optional[int]

class MediaListRequest(TypedDict, total=False):
    """`media.list`. Every filter is optional and they all have to match."""

    folder: Optional[str]
    # Only the files in this folder: `Sermons/2026`. `""` is the top of the library. Left out, every file in the tree.
    query: Optional[str]
    # Words that each have to appear in the file's path or its tags.
    subfolders: bool
    # With `folder`: the files in its subfolders too, any depth.
    tag: Any
    # Only the files with this tag, or with every one of these tags: `"easter"`, `["easter", "choir"]` or `"easter, choir"`.

class MediaListing(TypedDict, total=False):
    created: bool
    # True when the folder was not there and this listing made it, so a client can say "made the media folder" once instead of nothing.
    dir: str
    error: Optional[str]
    # Set when the directory itself could not be read, so the UI can say why the list is empty instead of just showing nothing.
    folders: List[str]
    # Every folder in the library, `Sermons/2026` style, sorted, empty ones included.
    items: List[MediaItem]

MediaMove = TypedDict("MediaMove", {
    "from": "str",
    "to": "str",
}, total=False)

class MediaMoveRequest(TypedDict, total=False):
    """`media.move`: move files into a folder, rename one, or both. The files move on disk; sources that use them are pointed at the new place."""

    folder: Optional[str]
    # The folder to move them into: `Sermons/2026`, or `""` for the top. Left out, they stay in their folder.
    force: bool
    # Move a file even while it is on programme. The source playing it is pointed at the new place, which restarts it on air.
    name: Optional[str]
    # One file, by its path in `media.list`.
    names: List[str]
    # Several files at once.
    new_name: Optional[str]
    # A new file name, keeping a clip or picture extension. One file only.

class MediaMoved(TypedDict, total=False):
    """What moved, and what was changed to follow it."""

    moved: List[MediaMove]
    # Each move, old path to new, relative to the media folder.
    updated: List[str]
    # What was pointed at the new places, in words: `source intro`.

class MediaTagRequest(TypedDict, total=False):
    """`media.tag`: change the tags of one file or several. Only what is named changes."""

    add_tags: Any
    # Tags to add, keeping the ones they have.
    name: Optional[str]
    # One file, by its path in `media.list`.
    names: List[str]
    # Several files at once.
    remove_tags: Any
    # Tags to take off, keeping the rest.
    tags: Any
    # Their tags from now on, replacing the ones they have. `[]` clears them.

class MediaTagged(TypedDict, total=False):
    """One file and its tags, as `media.tag` answers."""

    name: str
    tags: List[str]

class Meters(TypedDict, total=False):
    """`event/meters`: the programme bus and every source, in one message at 10 per second, rather than one message per meter as the legacy stream sends."""

    buses: Dict[str, Any]
    # Peak dBFS per channel, per audio bus id, after the bus master. Left out while there are no buses.
    program: List[float]
    # Peak dBFS per channel on the programme bus.
    sources: Dict[str, Any]
    # Peak dBFS per channel, per source id.

class MissingRequest(TypedDict, total=False):
    """`source.missing`: the ids a scene draws, or none for every source the mixer knows is not running."""

    ids: List[str]

class MissingSource(TypedDict, total=False):
    """One source that is not running, and what would bring it back."""

    action: Union[ErrorAction, None]
    # The button that fixes it, when the error carries one.
    error: Optional[str]
    # The error it failed with, which names the next step.
    id: str
    name: Optional[str]
    restore: bool
    # True when `source.restore` can ask for it again.
    type: Optional[str]
    # The kind, such as `camera/source`, when the mixer knows it.
    why: MissingWhy

class MixerStatus(TypedDict, total=False):
    ad: Union[AdStatus, None]
    # Present while an ad break is armed or running.
    audio: Union[AudioStatus, None]
    # The programme master, the buses and the cue marks. Left out by a core that has no audio desk.
    backend: BackendInfo
    multiview: MultiviewStatus
    outputs: List[OutputStatus]
    program: Optional[str]
    # Source currently on program, or None while the slate is showing. A scene of one full canvas item reports that item's source here too, so anything written against this before scenes existed still reads.
    running_time_ms: int
    # Program pipeline running time. Cues are scheduled against this, not against wall clock, so a client can place a break on a known frame.
    scene: Optional[str]
    # The scene on air, when one was taken by name.
    sources: List[SourceStatus]
    uptime_secs: int

class MoveItemRequest(TypedDict, total=False):
    """`scene.item.move` and `scene.item.copy`."""

    item: str
    scene: str
    to_scene: str
    # The scene it is going to.

class MultiviewLayout(TypedDict, total=False):
    """`event/multiview.layout`: how to read the binary frames that follow."""

    cells: List[CellAssignment]
    height: int
    id: int
    # Stable for as long as the cells are unchanged, and carried in the header of every frame, so a client that falls behind can tell which layout a late frame belongs to.
    width: int

class MultiviewStatus(TypedDict, total=False):
    cells: List[CellAssignment]
    # Cell index to source id, in reading order. Cell 0 is the program return when it is enabled.
    cols: int
    enabled: bool
    fps: int
    # Frame rate of the mosaic, so the UI can size its own expectations.
    height: int
    rows: int
    width: int

class NameRequest(TypedDict, total=False):
    """`media.convert` and `media.remove` name a file rather than an id."""

    name: str
    # File name as it appears in the media listing. The REST layer puts it in the path, where the transform rule calls it `id`, so both spellings are read.

class NetworkShareRequest(TypedDict, total=False):
    enabled: bool
    # True lets phones and other computers on the same network reach this mixer. False keeps it to this computer.

class NewKey(TypedDict, total=False):
    """A key as it is made, with its secret. Afterwards only an admin gets the secret again, one key at a time, from `channel.key.reveal`."""

    id: str
    label: str
    secret: str
    # The key. A list never carries it; `channel.key.reveal` reads it back.

class NodeInstance(TypedDict, total=False):
    detail: Optional[str]
    instance: str
    latency_ms: int
    state: str

class NodeListing(TypedDict, total=False):
    listening: bool
    # Whether this core is listening for nodes at all.
    nodes: List[NodeView]

class NodeName(TypedDict, total=False):
    id: str
    # The node's name, as it was enrolled.

class NodePlugin(TypedDict, total=False):
    name: str
    provides: List[str]
    version: str

class NodeView(TypedDict, total=False):
    """What `node.get` reports about one node, and what `node.list` reports about all of them."""

    address: Optional[str]
    clock_jitter_ms: float
    clock_offset_ms: float
    clock_synced: bool
    heartbeat_age_ms: int
    # Milliseconds since the last heartbeat. The same number `gmx_node_heartbeat_age_ms` carries.
    identity: Optional[str]
    instances: List[NodeInstance]
    # The instances it is hosting right now.
    name: str
    platform: Optional[str]
    plugins: List[NodePlugin]
    # The plugins this node has, name and version.
    provides: List[str]
    # The provide ids this node can run, `<plugin>/<provide>`.
    state: str
    # `online`, `offline`, or `expected` for a node listed in the config that has never dialled in.
    version: Optional[str]

class Ograf(TypedDict, total=False):
    """The OGraf manifest, in the subset this host reads. Everything else the file carries is kept in `rest` and passed on: OGraf is an EBU specification that will grow, and a key this build has not heard of is a key a newer client may want. Dropping it here would make the core the thing that has to be upgraded first."""

    description: Optional[str]
    id: str
    # The graphic's own id, as the OGraf file gives it.
    main: str
    # The module the web component is in, relative to the manifest.
    name: str
    schema: Any
    # The JSON Schema of the graphic's own data. What the inspector renders and what `scene.apply_graphic` fills by name.
    stepCount: int
    # How many steps `playAction` walks through. One means in and out.
    supportsNonRealTime: bool
    supportsRealTime: bool
    version: Optional[str]

OnLoss = TypedDict("OnLoss", {
    "after_secs": "float",
    "backup": "str",
    "duration_ms": "Optional[int]",
    "return": "ReturnMode",
    "return_after_secs": "float",
    "transition": "str",
}, total=False)

class OutputError(TypedDict, total=False):
    """What went wrong the last time this destination tried."""

    detail: str
    # The sink's own words with the key cut out. Empty when it said nothing.
    message: str
    # One or two sentences for a person: what happened and what to try.
    reason: OutputErrorReason

class OutputStats(TypedDict, total=False):
    """What one output is doing."""

    cpu_millicores: int
    encoder: Optional[str]
    id: str
    kbps: int
    reconnects: int
    rendition_text: str
    # `copy`, or what the plan gave it, such as `h264 1280x720`.
    state: str
    # waiting, connecting, live, reconnecting, failed, or off.
    steps: List[OutputStep]
    # What its picture goes through, in order: the decode, the scale and the encode, for an output that converts. Empty for a copy.

class OutputStatus(TypedDict, total=False):
    error: Union[OutputError, None]
    # Why the last attempt to connect failed, while it is not connected. Cleared once it is live. See `output_error`.
    has_key: bool
    # False while the address still carries a placeholder a preset wrote in for somebody to replace, such as `YOUR-STREAM-KEY`. The key itself never leaves the core, so this is how a client knows to put its own form up and say "needs a stream key" without ever seeing the key. True for an address with no key in it at all, an SRT one for instance, because there is nothing there for anybody to replace.
    id: str
    queue_secs: float
    # Seconds of encoded data waiting in the pre-muxer queue. A number that climbs and stays high means the destination cannot keep up.
    reconnects: int
    rendition: Union[RenditionChoice, None]
    # Per kind data from whatever plugin owns this output. Empty for the RTMP outputs the core builds itself. What this output asked to be made, when it asked: a rendition request or a preset. Absent means the programme encoder.
    shed: Optional[str]
    # Why the governor has this output's rendition stopped just now, while it has. The output stays connected and resumes by itself.
    state: OutputState
    uri_host: str

class OutputStep(TypedDict, total=False):
    """One step of an output's conversion."""

    accel: Optional[str]
    # The hardware family, `nvidia`, for a step that uses some.
    element: Optional[str]
    # The GStreamer element that does it, `nvh264enc`, where the plan names one. A scale on the CPU leaves the choice to the host.
    gpu: bool
    # Whether it runs on a GPU, its pictures in the GPU's memory.
    kind: str
    # `decode`, `scale` or `encode`.

class Override(TypedDict, total=False):
    """A sparse change to one item of a referenced scene."""

    crop: Union[Crop, None]
    opacity: Optional[float]
    params: Any
    transform: Union[Transform, None]
    visible: Optional[bool]

class PageInputRequest(TypedDict, total=False):
    """`source.page.input`."""

    events: List[PageEvent]
    # What the operator did, oldest first.
    id: str
    # Source id. A web page source drawn by the browser renderer.

class PageInputResult(TypedDict, total=False):
    """What `source.page.input` answers with."""

    dropped: int
    # Events dropped because the renderer was not keeping up. Pointer moves are the usual ones, and the next move puts the pointer right.
    id: str
    sent: int
    # Events handed to the renderer.

class PageNavigateRequest(TypedDict, total=False):
    """`source.page.navigate`."""

    action: PageAction
    id: str
    # Source id.
    url: Optional[str]
    # The address for `go`: http or https. A bare host such as `example.com` is taken as https.

class PageNavigateResult(TypedDict, total=False):
    """What `source.page.navigate` answers with."""

    action: PageAction
    id: str
    url: str
    # The address the source keeps. For `go` the new one; otherwise the one it had, since back, forward and reload are not saved.

class ParamsRequest(TypedDict, total=False):
    """`scene.params.set`."""

    scene: Optional[str]
    values: Dict[str, Any]

class Patch(TypedDict, total=False):
    """What changed in one transaction."""

    added: List[Record]
    client_seq: Optional[int]
    # The client's own sequence number, echoed back. A drag cannot wait for a round trip, so the client kit draws the move itself and reconciles when the echo arrives. Without this it cannot tell an echo of the move it has already drawn past from a correction, and the handle rubber bands backwards under the cursor. Every geometry command carries a `seq`; this is that number coming back.
    header: Union[HeaderChange, None]
    # The collection's own properties, when they changed. Absent for the ordinary case, which is every command that moves an item.
    label: Optional[str]
    # What the client called this change, for a label in an undo menu.
    removed: List[Id]
    scope: str
    # `document` today. `presence` (who is looking at what) is the other scope 11 section 4 names and is not implemented.
    seq: int
    # Monotonic, per core. A client that sees a gap asks for a fresh snapshot rather than guessing.
    source_client: Optional[str]
    # Whoever asked for the change, so a client can suppress the echo of its own edits and not fight its own optimistic drawing.
    updated: List[Update]

class PathCreateRequest(TypedDict, total=False):
    name: str
    # The new folder's name: one folder, no separators, not hidden.
    parent: str
    # The folder to make it in, as `path.list` names it.

class PathEntry(TypedDict, total=False):
    """One folder inside the one listed."""

    name: str
    path: str
    # Absolute, ready to pass back as `path`.
    writable: bool
    # Whether the mixer can write into it.

class PathExample(TypedDict, total=False):
    """One path `select` would take, with what it picks."""

    example: Any
    path: str

class PathListRequest(TypedDict, total=False):
    path: Optional[str]
    # The folder to list. Absent, empty or `~` is the mixer's home folder; a relative path is taken from there, and a bare drive letter such as `D:` is the top of that drive.

class PathListing(TypedDict, total=False):
    """What `path.list` and `path.create` answer with."""

    dirs: List[PathEntry]
    # The folders in it, sorted by name. Files are never listed.
    parent: Optional[str]
    # One level up, or null at the top of a drive or of `/`.
    path: str
    # The folder listed, absolute and with links resolved, written the way a person types it (`D:\Recordings`, never `\\?\D:\Recordings`).
    roots: List[PathRoot]
    truncated: bool
    # True when there were more than 500 and the rest were left out.
    writable: bool
    # Whether the mixer can write into this folder.

class PathRoot(TypedDict, total=False):
    """A place the picker may start from."""

    label: str
    # `Home`, `Media folder` and `Config folder`, then on Windows each drive as `C:`, `D:`, and on Linux and macOS `Computer` for `/` and each volume mounted under `/Volumes`, `/media`, `/run/media` or `/mnt` by its folder name.
    path: str

class PauseRequest(TypedDict, total=False):
    """`feed.pause` and `feed.binding.pause`."""

    id: str
    paused: bool
    # False starts it again. True when absent.

class PipelineDot(TypedDict, total=False):
    """What `pipeline.dot` answers with on `/rpc`. The REST route serves the same graph as `text/vnd.graphviz`, so `gmx dot | dot -Tsvg` needs no unwrapping."""

    dot: str
    # The graph itself, in the dot language.
    pipeline: str

class PipelineRequest(TypedDict, total=False):
    """Which pipeline to look at. A source id, an output id, `programme` or `multiview`. `pipeline.list` says what is running."""

    name: str

class PlanNode(TypedDict, total=False):
    """One node of a plan, as the page draws it."""

    cost: Cost
    encoder: Optional[str]
    # The catalogue id of the encoder, on an encode node.
    id: str
    # Stable across plans: `encode:programme:h264:1280x720p30:2800k:g2000`.
    kind: str
    # `source`, `copy`, `decode`, `scale`, `encode`, `audio-convert`, `audio-encode`, `mux`.
    reason: Union[PlanReason, None]
    serves: List[str]
    # The outputs it works for, each once (for a channel's plan, the destination ids), however many rungs of one ladder it serves.
    shed: Optional[str]
    # Set while the governor has this node stopped to keep what is on air.

class PlanReason(TypedDict, total=False):
    """Why the planner decided what it did."""

    code: str
    # `hardware`, `software-only`, `device-full`, `shape-unsupported`, `copied`, `transcoded`.
    text: str

class PlanRequest(TypedDict, total=False):
    """`rendition.plan`."""

    scope: Optional[str]
    # `programme` (the default) or `channel:<id>`.

class PlanTotals(TypedDict, total=False):
    cpu_millicores: int
    devices: Dict[str, Any]
    egress_kbps: int

class PlanView(TypedDict, total=False):
    """`rendition.plan`, and the `plan` of `event/rendition.plan`."""

    nodes: List[PlanNode]
    totals: PlanTotals

class PlayRequest(TypedDict, total=False):
    """`prompter.play`."""

    speed: Optional[float]
    # Rows a second to play at. Left out keeps the speed it has.

class PlayRequest2(TypedDict, total=False):
    """`replay.play`: load an event, or the last seconds of an angle, into a replay source and play it from the start."""

    angle: Optional[str]
    # The angle to show. The event's own angle, then the first angle.
    event: Optional[str]
    # The event to play. Without one, the last `seconds` of the angle.
    seconds: Optional[float]
    # How far back to start when no event is named. 10 when left out.
    source: Optional[str]
    # The source to play it on, added if it is not there. `replay` when left out.
    speed: Optional[float]
    # 1.0 is real time, 0.5 half speed, down to 0.1. 1.0 when left out.
    take: bool
    # Put it on air once it is loaded, as `program.take` would.
    transition: Union[Transition, None]
    # The transition for that take: a name such as `"fade"` or a stinger's object. A cut when left out.

class PlayStatus(TypedDict, total=False):
    """What `replay.play` and `replay.set` answer with."""

    angle: str
    duration_ms: int
    # How long it plays at this speed.
    event: Optional[str]
    position_ms: int
    # Where it is, in milliseconds of playback.
    source: str
    # The source it plays on.
    speed: float

class Playback(TypedDict, total=False):
    """The links of an output served as HLS from the control port, each with the output's viewer key on it. A channel's watch link is one too: `/hls/channel/<channel>/<destination>/index.m3u8?key=...`."""

    access: str
    # `keyed` (a player needs the viewer key) or `open`.
    dash_url_path: str
    # The same segments as a DASH MPD.
    master_url_path: str
    # `/hls/viewers/master.m3u8?show=bbc-one&key=...`.
    segment_ms: Optional[int]
    # The length segments are cut to, in milliseconds.
    segments: str
    # Which segments a player can fetch: `cmaf`, `ts` or `both`. Left out where the server does not say.
    viewers: int
    # Players that fetched something in the last two windows.

class PluginDescription(TypedDict, total=False):
    """The whole of one plugin, for an agent about to use it."""

    description: str
    enabled: bool
    hooks: List[str]
    instances: List[InstanceRecord]
    # Every running instance of it, with what it costs.
    manifest: Any
    # The manifest as JSON, every table of it.
    name: str
    problem: Optional[str]
    # Why it is not loaded, when it is not.
    provide_kinds: Dict[str, Any]
    # The kind of each of those, by id: `{"hls/player": "source"}`, so a picker offers a source whose id is not `source`.
    provides: List[str]
    # The type ids it contributes: what goes in `type` on a source, an output or a filter.
    root: str
    # Where it is installed.
    schemas: Dict[str, Any]
    # Per provide id, its settings schema.
    skills: Dict[str, Any]
    # Per provide id, the description line from its SKILL.md.
    source: str
    # Where it was installed from, as it was typed.
    tools: List[str]
    # Its MCP tools, as `gmx_<plugin>_<tool>`. Reachable with `search_tools`; never in the hot list.
    trust: str
    # What was checked about where this came from: "signed", "signed, digest only", or "custom, unreviewed". 06 section 4: an operator can only judge a plugin if the catalogue says what was checked.
    trust_detail: str
    # The sentence behind the label.
    version: str

class PluginListing(TypedDict, total=False):
    plugins: List[PluginRecord]
    plugins_dir: str
    # Where plugins are read from on this machine.

class PluginName(TypedDict, total=False):
    """Anything that names one plugin. The field is `id` because that is what the REST layer fills in from `/api/v1/plugins/{id}`, and a plugin's id is its name: the namespace of every id it contributes. `name` is accepted as well, for a JSON-RPC caller who wrote the obvious thing."""

    id: str

class PluginRecord(TypedDict, total=False):
    """One plugin as the core reports it."""

    description: str
    enabled: bool
    hooks: List[str]
    instances: List[InstanceRecord]
    # Every running instance of it, with what it costs.
    name: str
    problem: Optional[str]
    # Why it is not loaded, when it is not.
    provide_kinds: Dict[str, Any]
    # The kind of each of those, by id: `{"hls/player": "source"}`, so a picker offers a source whose id is not `source`.
    provides: List[str]
    # The type ids it contributes: what goes in `type` on a source, an output or a filter.
    root: str
    # Where it is installed.
    source: str
    # Where it was installed from, as it was typed.
    tools: List[str]
    # Its MCP tools, as `gmx_<plugin>_<tool>`. Reachable with `search_tools`; never in the hot list.
    trust: str
    # What was checked about where this came from: "signed", "signed, digest only", or "custom, unreviewed". 06 section 4: an operator can only judge a plugin if the catalogue says what was checked.
    trust_detail: str
    # The sentence behind the label.
    version: str

class PluginRemoved(TypedDict, total=False):
    provides: List[str]
    # What went with it, so a caller can see the blast radius.
    removed: str
    tools: List[str]

class PluginSettings(TypedDict, total=False):
    name: str
    schemas: Dict[str, Any]
    # The JSON Schema every surface renders, one per provide.
    settings: Dict[str, Any]

PluginUpdated = TypedDict("PluginUpdated", {
    "from": "str",
    "handshake_ms": "int",
    "plugin": "PluginRecord",
    "to": "str",
}, total=False)

class PresenceClient(TypedDict, total=False):
    """One client connected to `/rpc`."""

    client_id: str
    # The client id, as scene patches carry it in `source_client`.
    device: str
    # A guess at the device from its User-Agent: "iPhone Safari", "Windows Chrome", "gmx CLI". Empty when it sent none.
    label: Optional[str]
    # What to call it: the name the client gave itself with presence.set, else the token's label when the token has one.
    scene: Optional[str]
    # The scene this client says it is editing, when it said.
    since_ms: int
    # When it connected, in milliseconds since the Unix epoch.
    token: str
    # The token it connected with.
    you: bool
    # True for the connection asking.

class PresenceList(TypedDict, total=False):
    """`presence.list`, and the payload of `event/presence.changed`."""

    clients: List[PresenceClient]
    # Every connected client, oldest connection first.

class PresenceSetRequest(TypedDict, total=False):
    """`presence.set`: what this connection tells everybody else about itself."""

    label: Optional[str]
    # A name for this device that a person chose ("Sam's phone"). Omitted keeps the one it has; an empty string clears it.
    scene: Optional[str]
    # The scene this client is editing, by id or name. Null or omitted says it is editing none.

class PresetRef(TypedDict, total=False):
    """A preset named by id."""

    preset: str

class PresetsResult(TypedDict, total=False):
    """`rendition.presets`."""

    presets: List[RenditionPreset]

class PreviewClosed(TypedDict, total=False):
    """What `preview.close` answers with."""

    closed: bool
    target: str

class PreviewFrameRequest(TypedDict, total=False):
    """`scene.preview.frame`."""

    width: Optional[int]

class PreviewOpenRequest(TypedDict, total=False):
    """`preview.open {target}`."""

    target: str
    # `program`, or a source id.

class PreviewRequest(TypedDict, total=False):
    """`scene.preview.set`."""

    after_take: Union[AfterTake, None]
    # What Preview holds after a Take, for every client of this core: `same` (the default) keeps the scene just taken, `swap` arms the scene it replaced when the armed scene is taken. `program.take {}` takes what this leaves armed. Sent alone it changes the setting and nothing else; nothing is disarmed.
    draft: Optional[str]
    # A draft from `scene.edit.begin` for the preview to draw in place of the armed scene, which is how a designer sees what it is laying out. What is armed is left as it is, and `scene` is ignored. An empty string goes back to the armed scene; so does applying or discarding the draft.
    scene: Optional[str]
    # The scene to arm. Null or omitted disarms.

class PreviewSocket(TypedDict, total=False):
    """What `preview.open` answers with."""

    path: str
    # The Unix socket to connect to, absolute. Read it with `unixfdsrc` in GStreamer, or with the media contract's own reader.
    target: str
    transport: str
    # What is on the far end, so a client knows what to expect before it connects.

class ProfileChange(TypedDict, total=False):
    """`headend.profile.save` and `headend.profile.remove`."""

    channels: List[str]
    # The channels that take it, whose shows follow the change.
    id: str

class ProfileRemoveRequest(TypedDict, total=False):
    """`headend.profile.remove`."""

    id: str
    move_to: Optional[str]
    # The profile the channels that take this one move to. Left out, a profile some channel takes is not removed.

class ProfileSaveRequest(TypedDict, total=False):
    """`headend.profile.save`."""

    profile: TranscodeProfile

class ProgramState(TypedDict, total=False):
    """What `program.get` answers with, and what `program.take` returns so that no follow up read is needed."""

    ad: Union[AdStatus, None]
    # Present while an ad break is armed or on air.
    missing: List[str]
    # Sources the scene on air draws that this mixer does not have. The take went ahead without them and they draw nothing, so the slate or whatever sits under them shows through, until they are added back. Left out when every source is here.
    on_air: Optional[str]
    # What is on air, in one name: the scene when a scene is, whatever it holds, else the source, and null for the slate. `program` is null under a scene of more than one item, so read this to say what is up.
    preview: Optional[str]
    # The scene armed for the next `program.take` with no argument.
    previous: Optional[str]
    # The previous source, which is what `program.revert` would take back to.
    program: Optional[str]
    # Source on air, or null for the slate. A scene of one full canvas item reports that item's source here too, so anything written against this before scenes existed still reads.
    running_time_ms: int
    # Programme pipeline running time, in milliseconds.
    scene: Optional[str]
    # The scene on air, when one was taken by name.

class PrompterState(TypedDict, total=False):
    """`prompter.get`, and the payload of `event/prompter.changed`."""

    at_ms: int
    # When `position` was true, on the mixer's clock.
    cue: float
    # Where the cue line sits, as a fraction of the screen's height from the top. The row at `position` is drawn on it. 0.1 to 0.9.
    line_chars: int
    # The text size, as how many characters a row holds. Fewer is bigger. Every screen fits this many across its own width, so all of them break the rows in the same places. 12 to 80; 32 to start.
    margin: float
    # Space left on each side, as a percentage of the screen's width. 0 to 30.
    markers: List[Marker]
    mirror: bool
    # Flip the text left to right, for a screen read through beam splitter glass. A screen may override it for itself.
    now_ms: int
    # The mixer's clock as this was written, so a screen can tell how far its own clock is from it.
    playing: bool
    position: float
    # Where the prompter was at `at_ms`, in rows from the top. 2.5 is half way through the third row.
    revision: int
    # Moves on every change, so a screen can drop an answer older than the last event it applied.
    rows: int
    # How many rows it makes at `line_chars`.
    script: Optional[str]
    # The script on the prompter, or null when none is loaded.
    speed: float
    # Rows a second. Negative scrolls back. It applies only while `playing`.
    title: Optional[str]
    # Its title.
    updated_ms: int
    # When its text last changed, in milliseconds since the Unix epoch. A screen asks `prompter.rows` again when this or `line_chars` moves.

class PublishAddress(TypedDict, total=False):
    """Where an encoder is pointed for one protocol."""

    example: str
    # The whole address with `<key>` where the key goes.
    protocol: str
    # `rtmp`, `rtmps`, `srt` or `whip`.
    server: str
    # The address without the key: `srt://10.0.0.5:9000`.

class Record(TypedDict, total=False):
    """One scene or one item."""

    id: Id
    order: str
    # A fractional key. Siblings sort by it; see `order.rs`.
    parent: Union[Id, None]
    # The scene this item is in, or the group item it is a child of. Absent for a scene, which hangs off the document itself.

class RecordingFile(TypedDict, total=False):
    """The file a `file` destination writes: one per time the stream goes live."""

    bytes: int
    # Bytes written so far.
    duration_ms: int
    # How long it has been recording, or ran for once it has closed.
    name: str
    # `sunday-service-main-20261009-103000.ts`.
    open: bool
    # Whether it is still being written.
    path: str
    # The whole path on the machine running the mixer.

class Refused(TypedDict, total=False):
    """One file the import would not take."""

    file: str
    fix: str
    # What to do about it.
    reason: str
    # What was wrong with it.

class Relink(TypedDict, total=False):
    """One asset an import could not put back."""

    asset: Id
    items: List[str]
    # The items that draw it, by scene and item name, so the person fixing it knows what will be blank until they do.
    path: str
    # The path the document asks for.
    reason: str
    # Why it could not be used: missing, or a hash that does not match.

class RemoveDestinationRequest(TypedDict, total=False):
    """`channel.destination.remove`."""

    destination: str
    # The destination's id within the channel.
    id: str
    # The channel.

class RenameSceneRequest(TypedDict, total=False):
    color: Optional[str]
    name: Optional[str]
    scene: str

class RenditionAdvice(TypedDict, total=False):
    """One thing a refused rendition could be instead, as a button."""

    request: RenditionRequest
    # Send this as the output's `rendition` to take the advice.
    text: str
    # "720p30 H.264 on h264-videotoolbox fits".

class RenditionPlanEvent(TypedDict, total=False):
    """`event/rendition.plan`."""

    plan: PlanView
    scope: str

class RenditionPreset(TypedDict, total=False):
    """One built in preset."""

    available: bool
    # Whether this machine can make it.
    cost: Union[Cost, None]
    # What the whole preset would cost here (every rung, the scaling and the sound), as the governor prices it on this machine.
    group: str
    # `platform`, `ladder`, `audio` or `copy`, for grouping in a menu.
    id: str
    # `youtube-1080p30`, `abr-ladder-4`.
    ladder: Optional[List[RenditionRequest]]
    # Every rung, top first, for a ladder preset.
    request: RenditionRequest
    # The one rendition, or the top rung of a ladder.
    title: str
    # What the page shows: "YouTube 1080p30".
    why: Optional[str]
    # Why not, when it cannot.

class RenditionRequest(TypedDict, total=False):
    """What one output wants. A field left out means "whatever the source has", so an empty request is a plain copy."""

    audio: Union[AudioWant, None]
    container: Container
    # How the bytes are wrapped on the way out. FLV when left out.
    id: str
    # Slug, unique within the show or channel that asks. Left out, the output's own id is used.
    no_audio: bool
    # Drop the audio altogether.
    no_video: bool
    # Drop the video altogether (an audio only stream).
    video: Union[VideoWant, None]

class ReorderRequest(TypedDict, total=False):
    """`scene.item.reorder`."""

    after: Optional[str]
    # Put it in front of this one. With neither, it goes to the front.
    before: Optional[str]
    # Put it behind this one.
    draft: Optional[str]
    item: str
    scene: str
    seq: Optional[int]
    # A client's own sequence number, echoed on the patch.

class ReplayConfig(TypedDict, total=False):
    """The `[replay]` table. With no angles nothing is built."""

    angles: List[str]
    # The angles to record: source ids, and `programme` for the programme itself. Empty turns replay off.
    bitrate_kbps: int
    # The bitrate a source angle is encoded at, in kbit/s. 0 or left out is the programme's own bitrate.
    seconds: int
    # Seconds each angle keeps, 1 to 1800. 60 when left out.

class ReplayEvent(TypedDict, total=False):
    """One event: a stretch of time between an in point and an out point, the same stretch on every angle."""

    angle: Optional[str]
    # The angle it was marked on, which playback starts from.
    id: str
    # A slug the mixer gives it: `replay-1`, `replay-2`.
    in_ms: int
    # The in point, in milliseconds of the mixer's clock.
    name: str
    # What the desk shows. The id until it is renamed.
    out_ms: Optional[int]
    # The out point. Absent while the event is still open (marked in and not out yet).

class ReplaySetRequest(TypedDict, total=False):
    """`replay.set`: change the angle or the speed of a replay that is playing, from the frame it is on."""

    angle: Optional[str]
    source: Optional[str]
    speed: Optional[float]

class ReplayStatus(TypedDict, total=False):
    """`replay.get`: everything about replay on this mixer."""

    angles: List[AngleStatus]
    config: ReplayConfig
    events: List[ReplayEvent]
    # Every event, oldest first. An event whose stretch has left every ring is still listed until it is deleted, and plays nothing.
    now_ms: int
    # The mixer's clock now, in the same milliseconds as an event's points.
    on: bool
    # Whether anything is being recorded.

class Report(TypedDict, total=False):
    """What `project.import` answers with."""

    changes: List[Change]
    dry_run: bool
    failed: List[str]
    # What was tried and refused, each with the reason.
    name: str
    needs_restart: List[str]
    # Settings written to the file that take effect on the next start.
    page: Any
    # The page part of the file, for the page to put back.
    waiting: List[str]
    # What a person still has to do: a key to give again, a clip to copy.
    written_by: str

class Requirement(TypedDict, total=False):
    """One plugin the collection needs."""

    plugin: str
    # The plugin name, `ograf`.
    provides: List[str]
    # The provide ids used, `ograf/lower-third`, so a reader can see what the collection actually asks the plugin for.
    versions: str
    # A semver range, `^0.2.0`, or `*` when the exporter had no version to name because the plugin was not installed where the export ran.

class RestartAnswer(TypedDict, total=False):
    """`core.restart`: what happened."""

    how: RestartHow
    message: str
    # One sentence for a person: what happens now, or how to restart it.
    restarting: bool
    # True when the core is on its way out and will be started again. False when nothing would start it again, in which case it keeps running.

class RestartInfo(TypedDict, total=False):
    """`core.info.restart`: can this core be restarted from a client."""

    how: RestartHow
    possible: bool
    # True when `core.restart` will bring the core back by itself.

class Resync(TypedDict, total=False):
    """`event/resync`: the client fell behind and the stream has a hole in it."""

    dropped: int
    # How many events were dropped.
    from_seq: int
    # The last sequence number the client is known to have. Everything after it was dropped; re-subscribe for a fresh snapshot.

class Row(TypedDict, total=False):
    """One row of a script."""

    line: int
    # The line it came from, counting from 0.
    marker: bool
    # True for the rows of a marker line, drawn as a heading.
    text: str
    # The words, with any asterisks still in them.

class RowsAnswer(TypedDict, total=False):
    """`prompter.rows`: the script on the prompter, broken into rows."""

    line_chars: int
    # The width the rows were made at.
    rows: List[Row]
    script: Optional[str]
    updated_ms: int

class RtmpInfo(TypedDict, total=False):
    """The RTMP port every channel shares."""

    listening: bool
    # Whether the listener is running. False until the ingest plugin is installed and enabled.
    port: int
    problem: Optional[str]
    # Why not, and what to do, when it is not.
    urls: List[str]
    # `rtmp://<address>:<port>` for each address this machine has.

class Rtmps(TypedDict, total=False):
    """RTMPS for one channel: off, or on at a port."""

    enabled: bool
    port: int
    # The port it listens on while enabled. 443 is offered first.

class SaveRequest(TypedDict, total=False):
    name: str
    # The new preset's name. A slug: lower case letters, digits and hyphens.
    out: Optional[str]
    # Where to write it. Defaults to `~/.godwinmix/presets/<name>`.

class SaveRequest2(TypedDict, total=False):
    """`replay.save`: write an event, or the whole buffer of one angle, to an MP4 in the media folder without encoding it again."""

    angle: Optional[str]
    # The angle to save. The event's own, then `programme` if it is recorded, then the first angle.
    event: Optional[str]
    # The event to save. The whole buffer when left out.
    name: Optional[str]
    # The file's name, without a folder. Made from the time when left out.

class SaveStatus(TypedDict, total=False):
    """What `replay.save` answers with once the file is written."""

    angle: str
    bytes: int
    duration_ms: int
    name: str
    # The file, as the media library names it: `Replays/<name>.mp4`.
    path: str
    # Its absolute path on the mixer's machine.

class ScanRequest(TypedDict, total=False):
    """`headend.scan`."""

    interface: Optional[str]
    # The card to join a multicast group on.
    uri: str
    # The feed: `udp://@239.0.0.1:5000`, `rtp://@239.0.0.1:5000`, a unicast `udp://0.0.0.0:5000`, or any other MPEG-TS input a channel takes.
    wait_ms: Optional[int]
    # The longest to listen, in milliseconds, 2000 to 20000. Left out: 8000.

class ScanResult(TypedDict, total=False):
    """`headend.scan`'s answer."""

    error: Optional[str]
    # Set when nothing was read: what the input said, and what to check.
    listened_ms: int
    # How long it listened.
    programs: List[ScannedProgram]
    uri: str

class ScannedProgram(TypedDict, total=False):
    """One program of the multiplex."""

    channel: Optional[str]
    # The channel that already takes this program from this feed.
    kbps: Optional[int]
    name: str
    # From the SDT, when the feed sends one.
    number: int
    provider: str
    scrambled: bool
    # Scrambled packets seen: a program whose key is missing here.
    streams: List[str]
    # What the PMT lists, in its order: `h264`, `aac`, `teletext`.
    tracks: List[ScannedTrack]
    # The video and sound tracks with what their frames said in the time listened. Empty when the program sent no frame in that time.

class ScannedTrack(TypedDict, total=False):
    """One elementary stream of a program, as its PMT names it and its frames show it."""

    channels: Optional[int]
    codec: str
    # `h264`, `mpeg2`, `aac`, `ac3`.
    fps: Optional[float]
    height: Optional[int]
    interlaced: bool
    # The picture is sent as fields (1080i, 480i).
    kind: str
    # `video` or `audio`.
    lang: Optional[str]
    # ISO 639 code from the PMT, `eng`.
    pid: Optional[int]
    width: Optional[int]

class SceneListing(TypedDict, total=False):
    """`scene.list`."""

    scenes: List[SceneSummary]

class SceneRemoved(TypedDict, total=False):
    removed: str

class SceneRequest(TypedDict, total=False):
    """Anything that names one scene."""

    scene: str
    # The scene's name or its id.

class SceneSummary(TypedDict, total=False):
    """What `scene.list` answers with per scene."""

    armed: bool
    # True for the armed scene, which is the preview.
    color: Optional[str]
    id: Id
    items: int
    # How many items, groups counted with their children.
    name: str
    sources: List[str]
    # Every source the scene draws, so a picker can grey out one whose sources are missing without reading the whole document.

class SceneView(TypedDict, total=False):
    """One scene as a command answers with it."""

    canvas: Canvas
    color: Optional[str]
    findings: List[Finding]
    # What `scene.validate` would say about it, so a client shows a warning without asking again.
    geometry: List[Geometry]
    # Where each item actually lands, after groups are flattened and references resolved. Bottom of the stack first, which is the order the compositor takes them in.
    id: Id
    name: str
    records: List[Record]
    # The scene's own record and one per item, parents before children.

class Script(TypedDict, total=False):
    """One script, as `prompter.script.get` and `prompter.script.save` answer."""

    id: str
    # A slug: `evening-news`.
    text: str
    # Plain text. A line starting with `#` is a marker, `*word*` is drawn in italics and `**word**` in bold.
    title: str
    updated_ms: int
    # When it was last saved, in milliseconds since the Unix epoch.

class ScriptChanged(TypedDict, total=False):
    """`event/prompter.script.changed`."""

    id: str
    removed: bool
    # True when the script was removed.
    updated_ms: int

class ScriptIdRequest(TypedDict, total=False):
    """`prompter.script.get` and `prompter.script.remove`."""

    id: str

class ScriptList(TypedDict, total=False):
    """`prompter.script.list`."""

    on: Optional[str]
    # The one on the prompter now.
    scripts: List[ScriptSummary]
    # Every script, by id.

class ScriptSaveRequest(TypedDict, total=False):
    """`prompter.script.save`: make a script, or replace one with the same id."""

    id: Optional[str]
    # A slug. Made from the title when left out: "Evening news" is `evening-news`.
    text: str
    # The words. A line starting with `#` is a marker.
    title: str

class ScriptSummary(TypedDict, total=False):
    """One script in `prompter.script.list`, without its text."""

    bytes: int
    id: str
    lines: int
    # Lines as written, blank ones included.
    markers: List[str]
    # The names of its markers, in order.
    title: str
    updated_ms: int

class SearchRequest(TypedDict, total=False):
    """`plugin.search`."""

    term: str
    # A word to look for in a plugin's name, description or kind. Empty lists everything.

class SearchResult(TypedDict, total=False):
    """One plugin a marketplace lists."""

    description: str
    installed: bool
    # Whether it is already on this mixer.
    kinds: List[str]
    marketplace: str
    name: str
    source: str
    # What to pass to `plugin.add`.
    tier: str
    # custom, bronze, silver or gold. 06 section 4.
    version: str
    # The newest listed version this core's api range can run.

class SearchResults(TypedDict, total=False):
    """What `plugin.search` answers with."""

    marketplaces: List[str]
    # The marketplaces that were searched.
    results: List[SearchResult]

class SeekParams(TypedDict, total=False):
    """`source.seek`."""

    id: str
    # Source id.
    position_ms: float
    # Milliseconds from the start of the clip. Off either end is clamped rather than refused, so a scrubber flicked past the end lands there.

class SeekRequest(TypedDict, total=False):
    """`prompter.seek`: exactly one of these."""

    by: Optional[float]
    # Move this many rows on, or back when negative.
    fraction: Optional[float]
    # A fraction of the way through: 0 is the top, 1 the end.
    marker: Optional[str]
    # A marker by name, or by its number counting from 1 as a string ("2").
    row: Optional[float]
    # A row, from 0. 2.5 is half way through the third row.
    step: Optional[int]
    # Move this many markers on (1 is the next, -1 the one before). From inside a section, -1 goes to the start of that section.

class SendSetRequest(TypedDict, total=False):
    """`audio.send.set`: how much of one source goes to one bus."""

    bus: str
    level: float
    # 0.0 takes the source off the bus, 1.0 is unity, up to 10.0.
    source: str

class SessionInfo(TypedDict, total=False):
    """One signed in browser or device."""

    address: str
    # The address it signed in from, as the mixer saw it.
    created: str
    # When it signed in, RFC 3339 in UTC.
    current: bool
    # True for the session that made this call.
    device: str
    # The browser's own description of itself, shortened.
    expires: str
    # When it stops working unless the person signs in again.
    id: str
    # A short id for this session, to end it with `user.sign_out`. Never the secret.
    last_seen: Optional[str]
    # When this mixer last saw it, since the mixer started. Absent when it has not been seen since then.
    user: str

class SessionList(TypedDict, total=False):
    """`user.sessions`."""

    sessions: List[SessionInfo]

class SessionLogRequest(TypedDict, total=False):
    """`core.session_log`."""

    secs: int
    # How far back to read, in seconds. An hour by default, a day at most.

class SetDestinationRequest(TypedDict, total=False):
    """`channel.destination.set`. Change one destination, naming only what moves."""

    destination: str
    # The destination's id within the channel.
    enabled: Optional[bool]
    id: str
    # The channel.
    key: Optional[str]
    # A new stream key. Left out keeps the one it has; an empty string clears it, where the platform allows none.
    label: Optional[str]
    part_ms: Optional[int]
    # For a watch link: the LL-HLS part length, 100 to 333 ms and at most half a segment. 0 takes parts off.
    rendition: Union[RenditionChoice, None]
    # A new rendition. Left out keeps the one it has; `null` or `{"preset": "copy"}` goes back to sending the stream as it arrives.
    server: Optional[str]
    stream: Optional[str]
    ways: Optional[List[str]]
    # For a watch link: the ways it offers viewers, any of `fast`, `webrtc`, `llhls` and `hls`. `hls` is always offered. The other settings on the link's address stay as they are.

class SetFilterRequest(TypedDict, total=False):
    """`filter.set`."""

    id: str
    params: Dict[str, Any]
    # The settings to apply. Only the keys named are changed.

class SetItemRequest(TypedDict, total=False):
    """`scene.item.set`: a state assignment. Only the keys named move."""

    draft: Optional[str]
    duration_ms: Optional[int]
    # How long to take getting there, in milliseconds. 0 is a cut.
    easing: Optional[str]
    # `linear` or `ease`. Only meaningful with a duration.
    item: str
    props: Dict[str, Any]
    # Any of `name`, `transform`, `crop`, `opacity`, `blend`, `visible`, `locked`, `audio`, `content`, `enter`, `exit`. A key left out is left alone. `enter` and `exit` are `{type, edge, duration_ms, easing, on_take}` (type: cut, fade, slide, zoom, wipe), or null to clear one; an item hidden or shown on air plays them.
    scene: str
    seq: Optional[int]
    # A client's own sequence number, echoed on the patch so a drag can discard the echoes of moves it has already drawn past.

SetOnLossRequest = TypedDict("SetOnLossRequest", {
    "after_secs": "Optional[float]",
    "backup": "Optional[str]",
    "duration_ms": "Optional[int]",
    "id": "str",
    "return": "Union[ReturnMode, None]",
    "return_after_secs": "Optional[float]",
    "transition": "Optional[str]",
}, total=False)

class SetOutputRequest(TypedDict, total=False):
    """`output.set`. Change one destination in place, naming only what moves. The id picks the output and is never changed by this; renaming one is a remove and an add, because the id is what alerts, hooks and the runtime store call it."""

    id: str
    # The destination to change.
    policy: Optional[str]
    # "own" or "cdn", as `output.add`.
    queue_secs: Optional[float]
    # Seconds of encoded data to hold before the muxer.
    rendition: Optional[Dict[str, Any]]
    # A new rendition, as `output.add` takes it. `null` puts the output back on the programme's own encode; left out keeps what it has.
    uri: Optional[str]
    # The whole new address, stream key and all. Write only: no method ever reads it back, so leaving it out keeps the address already in force and a client can offer "change the buffer" without holding the key.

class SetSettingsRequest(TypedDict, total=False):
    """`plugin.settings.set`."""

    id: str
    settings: Dict[str, Any]
    # Only the keys named are changed.

class SetSourceRequest(TypedDict, total=False):
    """`source.set`: a full state assignment for one source. Every field is optional and only what is named moves, which is how every other setter in this protocol works. The one that matters here is `place`: it moves a running source between the core, a sidecar and a node. Unknown fields are refused rather than dropped. Serde's default is to ignore what it does not recognise, and a setter that answers 200 to a field it threw away is indistinguishable from one that saved it: the first party drawer sent `uri` here for months and told the operator it was saved."""

    color: Optional[str]
    # The colour the UI and the tally show it in. On the scene document, like the name.
    id: str
    # Source id. `source` is accepted too, which is what the scene side of this method has always been called with.
    latency_ms: Optional[int]
    # The latency budget in milliseconds, answered on the LATENCY query.
    name: Optional[str]
    # What to call it in the UI. Kept on the scene document, so every client, the tally and an agent read the same name.
    params: Optional[Dict[str, Any]]
    # Params for the source's own kind. Merged over what it has, the way a JSON merge patch is: a table is merged key by key, and `null` removes a key. `{"fields": {"headline": "x"}}` changes one field of a graphic.
    place: Union[Place, None]
    # Where it runs: `core`, `in-process`, `sidecar` or `node:<name>`.
    transport: Union[BridgeTransport, None]
    # How a remote source's media travels: `rtp`, `srt` or `whip`.

class SetSpec(TypedDict, total=False):
    """The pictures and settings of a virtual set."""

    background: str
    # The plate behind the presenter.
    foreground: Optional[str]
    # A desk or a frame in front of the presenter, transparent elsewhere.
    layout: Optional[str]
    # The layout. Default `virtual-set`.
    settings: Dict[str, Any]
    # The layout's settings: `presenter_scale` (0.3 to 1), `presenter_x` (0 to 1), `screen` (green, blue, none).

class Setup(TypedDict, total=False):
    """What a setup did, or would do."""

    applied: bool
    entry: Any
    # The MCP entry, for a client nothing is written for.
    name: str
    notes: List[str]
    prompt: str
    # A first thing to ask it.
    scope: SetupScope
    start: str
    # How to start the tool afterwards.
    tool: AgentTool
    writes: List[FileWrite]

class SetupRequest(TypedDict, total=False):
    """`agent.setup`."""

    dir: Optional[str]
    # The project folder, for `scope: project`. An absolute path.
    dry_run: bool
    # Answer every file it would write, and write nothing. The dispatcher reads it too, as it does on every destructive method.
    env: Dict[str, Any]
    # Environment for `godwinmix mcp`, such as GODWINMIX_URL for a mixer that is not the desktop app's. Written into the tool's config as given.
    scope: SetupScope
    # `user` (the default) writes into the home folder, `project` into `dir`.
    tool: AgentTool
    # claude, opencode, pi, codex, gemini, cursor, vscode or other.

class SetupRequest2(TypedDict, total=False):
    """`setup.start` and `setup.get`: one piece by name."""

    piece: str
    # `web`, or a first party plugin's name such as `camera`.

class SetupStatus(TypedDict, total=False):
    """One piece that lives outside the mixer's own program."""

    action: Union[ErrorAction, None]
    # The button that moves it on, when there is one: try again, or a command to copy.
    detail: Any
    # For a developer: where it looked, what it ran, where the log is.
    message: str
    # One or two plain sentences: what is happening and what comes next.
    piece: str
    # `web` for the browser renderer, otherwise the plugin's name.
    progress: Optional[float]
    # 0 to 1 while a download says how far it has got.
    state: SetupState
    title: str
    # What it gives a person, in their words: "Web pages", "Cameras".

class SfxImportRequest(TypedDict, total=False):
    """Import a file into a new pad, or replace the file of a pad of that name."""

    bus: Optional[str]
    gain_db: Optional[float]
    hotkey: Optional[str]
    label: Optional[str]
    name: Optional[str]
    # The pad's slug. Made from the label or the file name when left out.
    path: str
    # A path on the mixer's machine, or a file name in the media library.

class SfxList(TypedDict, total=False):
    """What `sfx.list` answers."""

    formats: List[str]
    # The file types `sfx.import` takes.
    pads: List[SfxPad]
    playing: List[SfxPlaying]

class SfxNameRequest(TypedDict, total=False):
    """One pad by name."""

    name: str

class SfxPad(TypedDict, total=False):
    """One pad."""

    bus: Optional[str]
    # The audio bus it plays into. Left out, it plays into the programme mix.
    duration_ms: Optional[int]
    # How long the file plays, once it has been read.
    file: str
    # The file in the library's `sfx/` folder.
    gain_db: float
    # Gain in dB, -60 to 12. 0 plays the file as it is.
    hotkey: Optional[str]
    # A key the UI fires it with, as a `KeyboardEvent.key` name: `F5`, `1`.
    label: str
    # What the button says.
    name: str
    # A slug: `applause`, `door-bell`.

class SfxPadReply(TypedDict, total=False):
    """What `sfx.import` and `sfx.set` answer."""

    pad: SfxPad

class SfxPlayRequest(TypedDict, total=False):
    """Fire a pad once."""

    bus: Optional[str]
    # Play into this bus this time instead of the pad's own.
    gain_db: Optional[float]
    # Gain in dB for this play instead of the pad's own.
    name: str

class SfxPlaying(TypedDict, total=False):
    """One pad that is playing now."""

    bus: Optional[str]
    # The bus it plays into, or none for the programme mix.
    duration_ms: int
    id: str
    # This one play: the pad's name and a count, `applause-3`.
    pad: str

class SfxSetRequest(TypedDict, total=False):
    """Change a pad in place. Only what is named moves; an empty `bus` or `hotkey` clears it."""

    bus: Optional[str]
    gain_db: Optional[float]
    hotkey: Optional[str]
    label: Optional[str]
    name: str

class SfxStopRequest(TypedDict, total=False):
    """Stop plays. With neither field, every pad that is playing stops."""

    id: Optional[str]
    # One play, by the id `sfx.play` answered.
    name: Optional[str]
    # Every play of this pad.

class SfxStopped(TypedDict, total=False):
    """What `sfx.stop` answers: the ids of the plays that were cut."""

    stopped: List[str]

class ShedNote(TypedDict, total=False):
    """One thing the governor stopped or slowed, and why."""

    what: str
    # "the 360p30 H.264 rendition for hls-main".
    why: str
    # The alert text.

class Show(TypedDict, total=False):
    """One show, as `show.list` and `event/show.changed` carry it."""

    alarms: Union[AlarmSettings, None]
    # The alarms a person set for it, when they set any.
    closed: bool
    # Closed from its tab: the page leaves it out of the tab row until `show.open`. Nothing of it is deleted. A show closed with `keep_running` is still running, and its `state` says so.
    compositing: bool
    # true: scenes, transitions and a programme encode, in a process of its own. false: one input straight to its outputs, in the shared direct host, with no compositor.
    cpu_millicores: int
    # Its process's CPU, in thousandths of one core, measured between two reads of `show.list`. Zero on the first read and while it is stopped.
    error: Optional[str]
    # Why it is not running, when it is not and a person did not ask.
    health: Health
    id: str
    # A slug: `main`, `second-room`.
    input: Union[InputSpec, None]
    # What it takes in. A show that composites makes it its one source.
    memory_mib: int
    # Its process's resident memory, in MiB.
    name: str
    on_air: Optional[str]
    # The scene, or the source, on its programme. None while it shows the slate or is not running.
    outputs: List[Destination]
    # The outputs of a show without compositing. A show that composites keeps its outputs inside it, under `output.*` with `?show=<id>`.
    programme_kbps: int
    # What its outputs are sending, summed, in kilobits a second.
    restarts: int
    # How many times the station has started it again after it died.
    state: ShowState

ShowAdd = TypedDict("ShowAdd", {
    "compositing": "Optional[bool]",
    "from": "Union[ShowFrom, None]",
    "input": "Union[InputSpec, None]",
    "name": "str",
    "outputs": "List[ShowOutputSpec]",
}, total=False)

class ShowAddManyRequest(TypedDict, total=False):
    """`show.add_many`."""

    dry_run: Optional[bool]
    # Left out: true. Says what would be made and what it would cost, and makes nothing.
    shows: List[ShowAdd]

class ShowAddManyResult(TypedDict, total=False):
    """`show.add_many`'s answer."""

    added: List[str]
    # The ids made, or that would be made on a dry run.
    dry_run: bool
    plan: BulkPlan
    refused: List[ShowRefused]

ShowAddRequest = TypedDict("ShowAddRequest", {
    "compositing": "Optional[bool]",
    "from": "Union[ShowFrom, None]",
    "input": "Union[InputSpec, None]",
    "name": "str",
    "outputs": "List[ShowOutputSpec]",
}, total=False)

class ShowChanged(TypedDict, total=False):
    """`event/show.changed`."""

    show: Show

class ShowCloseRequest(TypedDict, total=False):
    """`show.close`."""

    id: str
    keep_running: bool
    # true: it leaves the tab row and carries on, on air and sending, the way the desktop app keeps running in the background. Left out or false: it stops as well, and stays stopped across a restart of the station until `show.open`.

class ShowHealthEvent(TypedDict, total=False):
    """`event/show.health`."""

    health: Health
    id: str

class ShowList(TypedDict, total=False):
    """`show.list`."""

    current: str
    # The show a client reaches when it names none: the first one, which is the one the station was started with.
    shows: List[Show]

class ShowOutputAddRequest(TypedDict, total=False):
    """`show.output.add`."""

    enabled: Optional[bool]
    id: str
    # The show. `show` is taken as another name for it.
    key: Optional[str]
    # Write only.
    label: Optional[str]
    output: Optional[str]
    # The new output's own id, a slug. Made from the label when left out.
    params: HlsOutputParams
    platform: Optional[str]
    rendition: Union[RenditionChoice, None]
    uri: Optional[str]

class ShowOutputRemoveRequest(TypedDict, total=False):
    """`show.output.remove`."""

    id: str
    # The show. `show` is taken as another name for it.
    output: str

class ShowOutputSetRequest(TypedDict, total=False):
    """`show.output.set`. Names only what moves."""

    enabled: Optional[bool]
    id: str
    # The show. `show` is taken as another name for it.
    key: Optional[str]
    # A new key. Left out keeps the one it has.
    label: Optional[str]
    output: str
    # The output's id.
    params: HlsOutputParams
    # Replaces them all.
    rendition: Union[RenditionChoice, None]
    # Left out keeps what it has; `null` or `{"preset": "copy"}` goes back to a copy.
    uri: Optional[str]

class ShowOutputSpec(TypedDict, total=False):
    """An output as it is given to a show without compositing: an address, or a platform and a key."""

    enabled: Optional[bool]
    # On by default.
    id: Optional[str]
    # A slug, unique within the show. Made from the label when left out.
    key: Optional[str]
    # A platform's stream key. Write only: no method reads it back.
    label: Optional[str]
    params: HlsOutputParams
    # For an `hls://` output only.
    platform: Optional[str]
    # youtube, facebook, twitch, custom or srt. Left out: custom, which takes a whole address in `uri`.
    rendition: Union[RenditionChoice, None]
    # Left out: a copy of the input's own bytes, repackaged. Otherwise a rendition request or `{"preset": "youtube-720p30"}`, planned and admitted by the governor.
    uri: Optional[str]
    # The whole address: `srt://10.0.0.9:9000`, `rtmp://host/app/key`, `udp://239.2.2.2:5000`, `hls://viewers`. For a platform, its ingest server when it is not the platform's own.

class ShowRefused(TypedDict, total=False):
    """A show of `show.add_many` that was not made, and why."""

    data: Any
    index: int
    # Its place in `shows`, from 0.
    name: str
    why: str

class ShowRemoveManyRequest(TypedDict, total=False):
    """`show.remove_many`."""

    ids: List[str]

class ShowRemoveManyResult(TypedDict, total=False):
    """`show.remove_many`'s answer."""

    refused: List[ShowRefused]
    # Ids that were not removed, each with why.
    removed: List[str]

class ShowRemoved(TypedDict, total=False):
    """`show.remove`."""

    removed: str

class ShowRemovedEvent(TypedDict, total=False):
    """`event/show.removed`."""

    id: str

class ShowRenameRequest(TypedDict, total=False):
    """`show.rename`."""

    id: str
    name: str

class ShowSetRequest(TypedDict, total=False):
    """`show.set`. Names only what moves."""

    alarms: Union[AlarmSettings, None]
    # Alarm settings; the fields named move, the rest stay.
    compositing: Optional[bool]
    # true starts a show process whose one source is the input and moves the outputs to it; false goes back to a show without compositing, when it has one source and no scenes in use.
    id: str
    input: Union[InputSpec, None]
    name: Optional[str]

class ShowSetResult(TypedDict, total=False):
    """`show.set`'s answer: the show, and what a switch of compositing did."""

    alarms: Union[AlarmSettings, None]
    # The alarms a person set for it, when they set any.
    closed: bool
    # Closed from its tab: the page leaves it out of the tab row until `show.open`. Nothing of it is deleted. A show closed with `keep_running` is still running, and its `state` says so.
    compositing: bool
    # true: scenes, transitions and a programme encode, in a process of its own. false: one input straight to its outputs, in the shared direct host, with no compositor.
    cpu_millicores: int
    # Its process's CPU, in thousandths of one core, measured between two reads of `show.list`. Zero on the first read and while it is stopped.
    error: Optional[str]
    # Why it is not running, when it is not and a person did not ask.
    health: Health
    id: str
    # A slug: `main`, `second-room`.
    input: Union[InputSpec, None]
    # What it takes in. A show that composites makes it its one source.
    memory_mib: int
    # Its process's resident memory, in MiB.
    name: str
    on_air: Optional[str]
    # The scene, or the source, on its programme. None while it shows the slate or is not running.
    outputs: List[Destination]
    # The outputs of a show without compositing. A show that composites keeps its outputs inside it, under `output.*` with `?show=<id>`.
    programme_kbps: int
    # What its outputs are sending, summed, in kilobits a second.
    restarts: int
    # How many times the station has started it again after it died.
    state: ShowState
    switch: Union[SwitchReport, None]

class ShowStats(TypedDict, total=False):
    """One show's numbers, as `show.stats` answers them."""

    cpu_millicores: Optional[int]
    # What the show costs the machine, thousandths of a core: for a show that mixes, its process as last measured; for a direct show, its outputs' encodes summed. Left out while nothing has measured it.
    health: Health
    id: str
    input: Union[InputStats, None]
    # None for a show with no input, or before the host has counted any.
    outputs: List[OutputStats]
    work: ShowWork
    # `mix`, `transcode` or `copy`.

class ShowStatsList(TypedDict, total=False):
    """`show.stats`'s answer."""

    shows: List[ShowStats]

class ShowStatsRequest(TypedDict, total=False):
    """`show.stats`."""

    fields: Optional[List[str]]
    # Of `health`, `input` and `outputs`. Left out: all three.
    ids: Optional[List[str]]
    # Left out: every show.

class SignRequest(TypedDict, total=False):
    ip: Optional[str]
    # An address the link opens from and from nowhere else, for a link meant for one viewer.
    output: str
    # The HLS output, by id.
    ttl_secs: Optional[int]
    # How long the link works, in seconds: 3600 when left out, at most 2592000 (thirty days).

class SignedLink(TypedDict, total=False):
    expires: int
    # When it stops working, in Unix seconds.
    master_url_path: str
    # The multivariant playlist's path with the signed query on it. Put the page's origin in front of it for a link.

class SignedOut(TypedDict, total=False):
    """`user.sign_out`."""

    sessions_ended: int

class Snapshot(TypedDict, total=False):
    """`event/snapshot`: the full state, and where in the stream it sits."""

    seq: int
    state: MixerStatus

class SnapshotRequest(TypedDict, total=False):
    """`snapshot.get` on `/rpc` and through MCP. The REST route serves the same bytes raw, because an `<img>` tag cannot read base64 out of JSON."""

    allow_large: bool
    # Permit a width above the `[snapshot] max_width` ceiling.
    force: bool
    # Ignore the per client rate limit for this one request.
    id: str
    # "sheet", "program", or a source id. A `.jpg` on the end is accepted.
    width: Optional[int]
    # This many pixels across, keeping the aspect. Never enlarges. The programme is taken from itself, up to the canvas's width; a source is cut from its multiview cell, which is held wider for the request up to a 1920 wide mosaic. Omit for the `[snapshot] default_width` of 320, which is enough to see who is in shot; `width: 0` for the cell's own size, or the canvas's for the programme.

class SourceAudioState(TypedDict, total=False):
    """What a source's audio controls read back as, which is what the audio endpoint answers with. Wider than `SourceAudio` because the fader and the mute apply to every source, while the page and media balance belongs only to a superimposed one. Every number here is read off the elements after the request landed, so a request whose gain was clamped answers with the gain that took effect."""

    gain: float
    media: Optional[List[float]]
    muted: bool
    page: Optional[float]
    # Absent on anything but a superimposed source, which is the only kind with separate sounds to balance.

class SourceMeta(TypedDict, total=False):
    """A source's name, colour and tray folder, as this collection has them."""

    color: Optional[str]
    # Free text so a client can use whatever it draws with. Absent means the client picks one by kind.
    group: Optional[str]
    # A tray folder: a tag on the source, purely for finding things. Not a scene group, which is a thing on the canvas.
    name: Optional[str]

class SourceNotAdded(TypedDict, total=False):
    """A source the import found and did not add, and why."""

    id: str
    plugin: Optional[str]
    # The plugin that plays it, when that is what is missing, so a page can offer to install it.
    reason: str

class SourcePositionState(TypedDict, total=False):
    """Where a seekable source has got to, which is what the seek endpoint answers with. Both numbers are read back off the pipeline after the seek has landed, not taken from the request. A seek snaps to a key unit, so the frame an operator asked for and the frame they got are rarely the same millisecond, and a scrubber drawn from the request would sit a little away from the picture."""

    duration_ms: Optional[int]
    # Absent while the demuxer has not worked the duration out yet.
    position_ms: int

class SourceReport(TypedDict, total=False):
    """One line of the report: an OBS source and what happened to it."""

    obs_name: str
    obs_type: str
    # The OBS plugin type, for example `ffmpeg_source`.
    placements: int
    # How many items in the collection use it.

class SourceStatus(TypedDict, total=False):
    audio_idle_ms: Optional[int]
    # Same for audio. `None` here while `has_audio` is true means the source advertised an audio track that never produced a decoded sample.
    backup: Union[BackupState, None]
    # Where it stands with that backup: ready, lost, on the backup, or back and returning. Present whenever `on_loss` is.
    cell: Optional[int]
    # Index into the multiview grid, or None while the source has no cell.
    duration_ms: Optional[int]
    gain: float
    # The operator's fader for this source, 0.0 silent through 1.0 unity to a ceiling of 10.0. Read back off the volume element rather than remembered, so what the UI shows is what the pipeline is doing.
    has_audio: bool
    has_video: bool
    id: str
    muted: bool
    # Muted by the operator. Held apart from the fader so that unmuting returns the source to where it was rather than to unity.
    name: str
    on_loss: Union[OnLoss, None]
    # What to show when this source goes down, when it has a backup.
    position_ms: Optional[int]
    # Where this source has got to, and how long it runs, in milliseconds. `None` on anything not seekable, and on a seekable source whose duration the demuxer has not worked out yet.
    seekable: bool
    # True when this source can be scrubbed. A file can be. A camera, an RTMP feed or a page cannot, and asking one to is a mistake worth refusing rather than quietly doing nothing.
    state: SourceState
    uri: str
    video_idle_ms: Optional[int]
    # Milliseconds since the last video buffer, or None if none has arrived.

class SpeedRequest(TypedDict, total=False):
    """`prompter.speed`: one of `speed` or `by`. Shaped for something that follows the speaker as well as for a person: a plugin listening to the voice sends `speed` as often as it likes, and the screens follow without a jump, since the position carries on from where it was at the moment of the change."""

    by: Optional[float]
    # Add this to the speed it has: what a key or a Stream Deck button sends.
    speed: Optional[float]
    # Rows a second, -20 to 20. Negative scrolls back.

class StatsListing(TypedDict, total=False):
    instances: List[InstanceRecord]

class StreamAudio(TypedDict, total=False):
    channels: int
    codec: str
    kbps: int
    sample_rate: int

class StreamVideo(TypedDict, total=False):
    codec: str
    fps: float
    height: int
    kbps: int
    keyframe_ms: Optional[int]
    # How far apart the encoder's keyframes are, the longest of the last few gaps, once two have arrived. A new WebRTC viewer and an HLS segment wait for the next keyframe, so 1000 is best for low delay.
    width: int

class SubscribeRequest(TypedDict, total=False):
    """`core.subscribe`: which events, and which expensive streams."""

    events: List[str]
    # Event name patterns, matched against the part after `event/`. `*` matches one or more characters: "program.*" matches `event/program.took`. An empty list subscribes to everything.
    ext: Ext
    # The expensive streams this client wants. Nothing here runs unless a client asks for it.
    show: Optional[str]
    # Which show this connection follows, on a station running several. The station opens the connection to that show from here on. Omitted means the show the URL named with `?show=`, or the first show.

class SubscribeResult(TypedDict, total=False):
    """What `core.subscribe` answers with, before the snapshot arrives."""

    client_id: Optional[str]
    # Who this connection is: the `source_client` its scene patches carry, and its id in presence.list. `<token id>.<name>`.
    events: List[str]
    # The event patterns now in force.
    ignored_ext: List[str]
    # `ext` keys this build ignored. Empty on a build that knows them all.
    seq: int
    # The sequence number the snapshot that follows is current as of.

class SwitchReport(TypedDict, total=False):
    """What a switch of compositing did, in `show.set`'s answer."""

    compositing: bool
    # What the show does now.
    gap_ms: Optional[int]
    # From the moment the outputs stopped where they were to the moment every one of them was live again where they went. None when they were not all live within the wait, or there were none.
    note: str
    # What a person should know: an output that was still connecting when the answer was sent, and so on.
    outputs: List[str]
    # The outputs that moved.

class TakeRecord(TypedDict, total=False):
    """One take, as `program.history` reports it."""

    at_running_time_ms: int
    # Programme running time the cut landed on.
    by: str
    # Token id that asked for it, or "core" when the mixer did it itself.
    seq: int
    # Event sequence number the take was published under.
    source: Optional[str]
    # What went on air. Null is the slate.

class TakeRequest(TypedDict, total=False):
    """`program.take`: put a source on programme."""

    at_running_time_ms: Optional[int]
    # Programme running time to land the cut on, in milliseconds. Omit for immediate. Read the current running time from `core.info` or a status snapshot first.
    scene: Optional[str]
    # The scene to take, by name or by id. `source` wins when both are given; with neither, the armed scene goes on air.
    source: Optional[str]
    # Id of the source to put on air.
    transition: Union[Transition, None]
    # "fade", or {type, duration_ms, params}. Absent is a cut.

class TalkbackRequest(TypedDict, total=False):
    """`guest.talkback.set`."""

    guest: Optional[str]
    # The guest to talk to. Left out, every guest that is live or joining.
    on: bool
    # Hold talkback (true) or let it go (false).
    source: Optional[str]
    # Another input to talk with, such as a microphone on the mixer. It is muted on the programme from then on, for as long as it is the talkback source. Left out, the source stays what it was.

class TalkbackState(TypedDict, total=False):
    """Talkback as it stands."""

    held: List[str]
    # The guests it is held into now.
    present: bool
    # Whether that source is in the mixer now.
    source: str
    # The source that talks: `guest-talkback` (the operator's browser microphone, published to `/guest/talkback/whip`) unless another input was chosen. It is kept muted on the programme.

class Tally(TypedDict, total=False):
    """`event/tally`."""

    sources: Dict[str, Any]
    # Source id to "program", "preview" or "off".

class TaskRequest(TypedDict, total=False):
    task_id: str
    # The id a long running method answered with. Spelled `id` on the REST route, where it is in the path, and `task_id` everywhere else, which is what 03 section 6 calls it.

class TaskView(TypedDict, total=False):
    """What `task.get` answers with."""

    age_secs: int
    # Seconds since the task was started.
    error: Optional[str]
    kind: str
    # The method that started it, so a client reading a list knows what it is looking at.
    poll_interval_ms: Optional[int]
    # How long to wait before asking again, while it is still running.
    progress: Optional[float]
    # 0 to 1 where the work can say, absent where it cannot.
    result: Any
    # The body the method would have answered with, once it is done.
    stage: Optional[str]
    # What it is doing now, one word, where the work says: `downloading`, `installing` and `starting` for `plugin.add`.
    state: TaskState
    task_id: str

class TemplateCheckRequest(TypedDict, total=False):
    """`template.check`: read a template the way `template.save` and `source.add` would, without writing anything, and say what to fix."""

    html: Optional[str]
    # An HTML template's whole document.
    name: Optional[str]
    # Or a template by name, as `template.list` gives it.
    svg: Optional[str]
    # An SVG template's whole document.

class TemplateChecked(TypedDict, total=False):
    """The answer to `template.check`."""

    ok: bool
    # True when nothing at level `error` was found.
    problems: List[TemplateProblem]
    template: Union[TemplateInfo, None]
    # The template as it reads, when it reads at all.

class TemplateDoc(TypedDict, total=False):
    """A template and its SVG."""

    category: Optional[str]
    # What sort of graphic it is, for a picker: lower-third, ticker, bug, score, title, background, foreground, countdown, slate. HTML only.
    description: str
    fields: List[TemplateField]
    format: TemplateFormat
    # `svg` (absent) or `html`.
    height: int
    html: Optional[str]
    # The HTML as written, for an HTML template.
    name: str
    # The name `template:<name>` adds it by: a pack name such as `news-lower-third`, or a library file name such as `my-bar.svg`.
    opaque: bool
    # True for a design that covers the whole picture on purpose: a background, a title card, a slate. HTML only.
    origin: TemplateOrigin
    out_ms: Optional[int]
    # How long its own way out takes, in milliseconds. Give the scene item `"exit": {"type": "hold", "duration_ms": <this>}` so it stays drawn while it plays. HTML only.
    svg: str
    # The SVG as written, with its `{{field}}` markers in place. Empty for an HTML template.
    title: str
    uri: str
    # The address to give `source.add`.
    width: int
    # The size the SVG declares, which is the canvas it was designed on.

class TemplateField(TypedDict, total=False):
    """One named field of a template."""

    default: str
    # What it shows when the source's params do not say. For `accent`, `text` and `panel` the station's brand colours come before this.
    fit: Optional[float]
    # The width, in the template's own units, a text holding this field is shrunk to fit inside. Absent for a field that is never shrunk.
    label: str
    # What a form calls it.
    name: str
    # The name in `{{name}}` and in `params.fields`: lower case letters, digits and underscores.
    type: FieldType

class TemplateFields(TypedDict, total=False):
    """The answer to `template.fields`."""

    fields: List[FieldValue]
    id: str
    path: str
    # Where a client sets a field with `source.set`: `params.fields.<name>`.
    template: str
    # The template's name.

class TemplateFieldsRequest(TypedDict, total=False):
    """`template.fields`: the fields of a running graphic."""

    id: str
    # The source id of a `template/source`.

class TemplateGetRequest(TypedDict, total=False):
    """`template.get`."""

    name: str
    # A pack name or a library file name, as `template.list` gives it.

class TemplateInfo(TypedDict, total=False):
    """One template, as `template.list` and `template.get` describe it."""

    category: Optional[str]
    # What sort of graphic it is, for a picker: lower-third, ticker, bug, score, title, background, foreground, countdown, slate. HTML only.
    description: str
    fields: List[TemplateField]
    format: TemplateFormat
    # `svg` (absent) or `html`.
    height: int
    name: str
    # The name `template:<name>` adds it by: a pack name such as `news-lower-third`, or a library file name such as `my-bar.svg`.
    opaque: bool
    # True for a design that covers the whole picture on purpose: a background, a title card, a slate. HTML only.
    origin: TemplateOrigin
    out_ms: Optional[int]
    # How long its own way out takes, in milliseconds. Give the scene item `"exit": {"type": "hold", "duration_ms": <this>}` so it stays drawn while it plays. HTML only.
    title: str
    uri: str
    # The address to give `source.add`.
    width: int
    # The size the SVG declares, which is the canvas it was designed on.

class TemplateList(TypedDict, total=False):
    """The answer to `template.list`."""

    errors: List[str]
    # Library files that look like templates and would not read, and why.
    templates: List[TemplateInfo]

class TemplateProblem(TypedDict, total=False):
    """One thing wrong with a template, and what to do about it."""

    fix: str
    # What to change, in words a model can act on.
    level: str
    # `error` stops it being saved or drawn; `warning` is drawn as it is.
    problem: str
    # What is wrong, quoting the part of the file it is in.

class TemplateSaveRequest(TypedDict, total=False):
    """`template.save`: check an SVG template and write it into the media library."""

    html: Optional[str]
    # The whole HTML document of an HTML template, saved as `<name>.html`.
    name: str
    # The file name, ending `.svg` or not (it is added). One segment, no slashes.
    replace: bool
    # Write over a library file of the same name. Every source drawing it is drawn again with the new SVG, on air, with no rebuild.
    svg: str
    # The whole SVG document. Leave it empty and give `html` to save an HTML template.

class TemplateSaved(TypedDict, total=False):
    """The answer to `template.save`."""

    path: str
    # Where it was written on the mixer.
    redrawn: List[str]
    # The sources drawing this template that were drawn again with it.
    template: TemplateInfo

class ThumbnailRequest(TypedDict, total=False):
    """`program.thumbnail`."""

    width: Optional[int]
    # Pixels across, 16 to 320, made even. 320 when left out.

class TlsInfo(TypedDict, total=False):
    """`core.info.tls`: what the control port answers HTTPS with. Enough for a page to say "open this address, accept the certificate warning once, and check the fingerprint is this one"."""

    authority: Optional[str]
    # SHA-256 of the machine's local certificate authority, which signed a certificate this mixer made and is what a phone is told to trust. Its certificate is served at `/ca.crt`. Absent for an operator's own.
    fingerprint: str
    # SHA-256 of the certificate, upper case hex in colon separated pairs, the way a browser's certificate viewer shows it.
    names: List[str]
    # The host names and addresses a self signed certificate was made for. Empty for an operator's own certificate.
    source: str
    # Where the certificate came from: `self_signed` (made by this mixer) or `files` (the operator's own, from `[control.tls] cert` and `key`).
    urls: List[str]
    # `https://` addresses this mixer can be opened at, the LAN one first.

class TokenCreateRequest(TypedDict, total=False):
    """`token.create`."""

    id: Optional[str]
    # A slug to use as the id. Made from the label when absent, with `-2`, `-3` on the end when that one is taken.
    label: Optional[str]
    # What a person calls the device: "Sam's phone". Defaults to "Phone".
    scope: Scope
    # `read`, `operate` (the default) or `admin`.

class TokenCreated(TypedDict, total=False):
    """What `token.create` answers with. The only time the secret is shown."""

    created: str
    # When it was made, RFC 3339 in UTC.
    id: str
    # Recorded against every take in `program.history`, like any token id.
    label: str
    scope: Scope
    token: str
    # The secret. Send it as `Authorization: Bearer <token>`, or open the page at `https://<host>:<port>/#token=<token>`. It cannot be read back.

class TokenInfo(TypedDict, total=False):
    """What the calling token is allowed to do, echoed back so a surface can grey out what it cannot reach instead of discovering it at the first refusal."""

    confirm: str
    # "none" or "required": whether destructive calls need a confirm token.
    id: str
    profile: str
    # MCP tool profile this token is meant for: "standard", "minimal" or "headend".
    rehearsal: bool
    scopes: List[str]

class TokenList(TypedDict, total=False):
    """`token.list`."""

    tokens: List[DeviceToken]

class TokenRevokeRequest(TypedDict, total=False):
    """`token.revoke`."""

    id: str
    # The device token's id, from `token.list`.

class TokenRevoked(TypedDict, total=False):
    """What `token.revoke` answers with."""

    revoked: DeviceToken

class TokenSafety(TypedDict, total=False):
    """A token's own safety numbers, `[[tokens]] safety = { .. }`. The core's `[safety]` table is the default. A human token may move any of these in either direction; a token marked `agent` may only make them harder, which is enforced in `godwinmix_core::safety`. Held here rather than in the engine because the dispatcher has the token and not the config."""

    flash_guard: Optional[bool]
    max_takes_per_minute: Optional[int]
    min_hold_ms: Optional[int]

class ToolCallRequest(TypedDict, total=False):
    """`tool.call`."""

    arguments: Any
    # The tool's own arguments, as its input schema describes them.
    name: str
    # `<plugin>/<tool>`, or the bare tool name when only one plugin has it.
    source: Optional[str]
    # A source id, for a tool of a source plugin. A source plugin runs one process per source, and this says which one answers: `skip` on the playlist called `lobby`, not on every playlist.

class TranscodeProfile(TypedDict, total=False):
    """One conversion. `video` and `audio` are a rendition's wants: left out, that half is passed through as it comes, so a profile with neither is a pass through."""

    audio: Union[AudioWant, None]
    builtin: bool
    # True for a built in profile, which cannot be changed or removed. Set by the station; ignored when sent.
    id: str
    # A slug. The built in ones are listed by `headend.channel.list`.
    ladder: List[VideoWant]
    # Further pictures of the same programme for the HLS output, each a variant of its own in the master playlist beside `video`, so a player on a weak connection can step down: 720p under a 1080p `video`, say. Every one shares the sound. A field left out of one is taken from `video`, so a rung can be just a size and a bitrate. The channel's other outputs carry `video` alone. Needs `video`.
    name: str
    # What the screen calls it.
    video: Union[VideoWant, None]

class Transform(TypedDict, total=False):
    """Where an item sits and how it is sized."""

    align: Align
    anchor: Vec2
    # Normalised 0 to 1 within the item's own box: (0,0) top left, (0.5,0.5) centre, (1,1) bottom right.
    fit: Fit2
    frame: Union[Frame, None]
    # The rectangle the content is fitted into, in canvas pixels. Absent means the content's own size, scaled.
    position: Vec2
    # Canvas pixels, of the item's anchor point.
    rotation: float
    # Degrees, clockwise, about the anchor.
    scale: Vec2

class Transition2(TypedDict, total=False):
    """A named transition between two scenes."""

    duration_ms: int
    id: Id
    name: str
    params: Any
    type: str

class TransitionCatalogue(TypedDict, total=False):
    """`program.transitions`: every transition a take may name on this core."""

    default_duration_ms: int
    # What a name on its own runs for, in milliseconds.
    directions: List[str]
    # The directions `wipe`, `slide` and `push` take.
    easings: List[str]
    # The four easings every transition takes as `params.easing`.
    edges: List[str]
    # The edges an item transition takes.
    item_transitions: List[str]
    # What an item's `enter` and `exit` may be.
    max_duration_ms: int
    # The longest a transition may run, in milliseconds.
    transitions: List[TransitionEntry]

class TransitionEntry(TypedDict, total=False):
    """One name a take accepts."""

    duration_ms: Optional[int]
    # The duration a collection stores with it.
    name: str
    origin: str
    # `built-in`, `collection` (a named transition the scene collection stores) or `plugin`.
    params: List[str]
    # The params it reads, for a built in one.
    type: str
    # The type underneath a collection's name, which is the name itself for the other two.

class TransitionRequest(TypedDict, total=False):
    """How a take gets there. See docs/reference/transitions.md."""

    duration_ms: Optional[int]
    # How long it takes. 0 is a cut.
    params: Dict[str, Any]
    # direction, easing, colour, clip... See list_transitions.
    type: str
    # fade, wipe, slide, push, zoom, dip... See list_transitions.

class UiDefaults(TypedDict, total=False):
    """What a surface starts with: the layout, the theme and the gallery mode. Chosen by a preset (`preset.apply`), carried in `core.info` and pushed as `event/ui.changed`. None of it changes what the core does. It exists so the first page a volunteer sees is the one their preset chose rather than the one the last person to use this browser chose. 05 section 3b is where the four gallery modes are defined."""

    gallery: Optional[str]
    # `live`, `snapshot`, `icon` or `label`. Absent means the surface asks the machine, which is what `gmx doctor` proposes.
    layout: Dict[str, Any]
    # Slot to panels, top to bottom. Empty means the surface's own default.
    preset: Optional[str]
    # The preset that set these, so a surface knows one has been applied.
    theme: Optional[str]
    # A theme id the surface resolves, for example `dark` or `calm`.

class UiStyle(TypedDict, total=False):
    """What `ui.style.get` and `ui.style.set` answer."""

    bytes: int
    css: str
    # The stylesheet as kept, empty when there is none.
    href: str
    # Where the page loads it from.
    max_bytes: int
    version: int
    # Changes each time it is set, so a page can ask for the new one past its cache: `/custom.css?v=<version>`.

class UiStyleSetRequest(TypedDict, total=False):
    """`ui.style.set`."""

    css: str
    # The whole stylesheet. An empty one puts the theme back as it was.

class Update(TypedDict, total=False):
    """One record as it was and as it is."""

    after: Record
    before: Record

class UpdatePluginRequest(TypedDict, total=False):
    """`plugin.update`."""

    id: str
    source: Optional[str]
    # Where the new build comes from. Defaults to wherever this plugin was installed from last time.

class UserAddRequest(TypedDict, total=False):
    """`user.add`."""

    confirm: ConfirmPolicy
    name: str
    # Lower case letters, digits, `.`, `-` and `_`, up to 32 characters.
    password: str
    # At least 8 characters.
    role: Role
    # `view`, `operate` (the default) or `admin`.

class UserChanged(TypedDict, total=False):
    """What `user.add`, `user.update`, `user.reset_password` and `user.remove` answer with."""

    sessions_ended: int
    # How many sessions the change ended.
    user: UserInfo

class UserInfo(TypedDict, total=False):
    """One account, without its password."""

    confirm: ConfirmPolicy
    # `required` asks for a confirmation before a destructive call.
    created: str
    # When it was made, RFC 3339 in UTC.
    disabled: bool
    # A disabled account cannot sign in, and its sessions are ended.
    name: str
    # The username. Also the id every take is recorded against in `program.history`.
    role: Role
    safety: Union[TokenSafety, None]
    sessions: int
    # How many sessions are signed in now.

class UserList(TypedDict, total=False):
    """`user.list`."""

    users: List[UserInfo]

class UserNameRequest(TypedDict, total=False):
    """`user.remove` and `user.sessions`."""

    name: str

class UserPasswordRequest(TypedDict, total=False):
    """`user.reset_password`."""

    name: str
    password: str
    # The new password, at least 8 characters.

class UserSessionsRequest(TypedDict, total=False):
    """`user.sessions` with no name lists everybody's."""

    name: Optional[str]

class UserSignOutRequest(TypedDict, total=False):
    """`user.sign_out`: one session by its id, or every session of one user."""

    name: Optional[str]
    session: Optional[str]

class UserUpdateRequest(TypedDict, total=False):
    """`user.update`: whatever is given changes, the rest stays."""

    confirm: Union[ConfirmPolicy, None]
    disabled: Optional[bool]
    # True ends every session of the account at once and refuses its sign in.
    name: str
    role: Union[Role, None]

class ValidateRequest(TypedDict, total=False):
    scene: Optional[str]
    # Leave it out to check the whole collection.

class Validation(TypedDict, total=False):
    """`scene.validate`."""

    findings: List[Finding]
    ok: bool
    # True when there is nothing to fix.

class Vec2(TypedDict, total=False):
    """A point or a pair of factors."""

    x: float
    y: float

class VideoShape(TypedDict, total=False):
    """A picture as it is: codec, size, rate, bitrate."""

    bitrate_kbps: int
    # Measured or configured. 0 when unknown (a raw source).
    codec: VideoCodec
    fps: Fps
    height: int
    keyframe_ms: int
    # 0 when unknown.
    width: int

class VideoWant(TypedDict, total=False):
    """The video an output wants. Every field left out is taken from the source."""

    aspect: Union[SourceAspect, None]
    # The shape the source's picture is shown at, which `pad` and `crop` fit by. Left out (`auto`), the shape the stream says: a 704x480 picture flagged 16:9 fills a 16:9 frame. `16:9` or `4:3` overrides it for a broadcaster that flags its picture wrong.
    bframes: Optional[int]
    # B frames between references. The catalogue's (none, for live) when left out.
    bitrate_kbps: Optional[int]
    # Target bitrate. A copy is kept when the source is within `bitrate_tolerance` of it.
    bitrate_tolerance: Optional[float]
    # Fraction either way a source's bitrate may differ and still be copied. 0.25 when left out.
    codec: Union[VideoCodec, None]
    deinterlace: Union[Deinterlace, None]
    # Off when left out: an interlaced picture is scaled as it comes.
    deinterlace_method: Union[DeinterlaceMethod, None]
    # How a deinterlace makes the missing lines. `yadif` when left out. It runs on the CPU whatever the method: GStreamer has no GPU deinterlace, so on an NVIDIA card the picture goes down for it and back up, and the scale and the encode stay on the card.
    encoder: Union[EncoderPick, None]
    # Only a GPU encoder, or only one on the CPU. Left out, the planner takes a GPU encoder first and the CPU when the GPU is full or has none of this codec.
    fit: Union[Fit, None]
    # How a picture of another shape goes into the size asked for. Pad when left out, in black, which is what scaling has always done.
    fps: Union[Fps, None]
    gpu: Union[GpuPick, None]
    # Which NVIDIA GPU the decode, the scale and the encode run on. Left out, the station's `[hardware] gpus` decides: the first card, or spread over every card as `auto` is. A channel placed by `auto` stays on its card while it runs; `gpu.rebalance` places it again. A card this machine does not have is taken as `auto`.
    height: Optional[int]
    keyframe_frames: Optional[int]
    # Keyframe interval in frames of the source's own rate, as Flussonic's `gop` is written. Taken over `keyframe_ms` when both are set.
    keyframe_ms: Optional[int]
    # Keyframe interval. Renditions in one ladder share it.
    match_source: Union[MatchSource, None]
    # Convert a larger source at its own size: a source taller than `height` comes out at its own height, up to `max_height`, with the frame's shape kept, and a smaller one at `width` x `height`. So one profile at 1280x720 with `max_height` 1080 makes 1080p of an HD source and 720p of the rest.
    pad_color: Optional[str]
    # The colour of the bars a pad fit adds, `#rrggbb`. Black when left out.
    preset: Optional[str]
    # The encoder's speed and quality preset in its own words (`p4` on NVENC, `veryfast` on x264). The catalogue's when left out.
    width: Optional[int]

class VitalsConfig(TypedDict, total=False):
    """`[vitals]`, and what `vitals.set` changes: the thresholds, and whether to keep a mosaic up for the picture alarms while nobody is looking."""

    alarms: bool
    black_luma: int
    # An 8 bit luma at or under which a pixel counts as black. 38 is ten percent of the way from video black (16) to white (235), the figure ffmpeg's blackdetect uses.
    black_ratio: float
    # The share of pixels that must be black for the picture to be.
    black_secs: float
    # Seconds a picture must stay black before `black` is raised. 0: off.
    cc_errors: int
    # Continuity errors within `window_secs` that raise `cc-errors`. 0: off.
    freeze_diff: float
    # The mean luma difference between two samples, 0 to 1, under which the picture counts as unchanged.
    freeze_secs: float
    # Seconds a picture must stay unchanged before `freeze` is raised. 0: off.
    loss: int
    # Packets lost within `window_secs` that raise `loss`. 0: off.
    silence_db: float
    # The peak level in dBFS under which the sound counts as quiet.
    silence_secs: float
    # Seconds the sound must stay quiet before `silence` is raised. 0: off.
    stall_secs: float
    # Seconds without a single packet of input before `stall` is raised.
    window_secs: float
    # The window the two counters are judged over.

class WatchWays(TypedDict, total=False):
    """The ways a watch link offers, read off its address."""

    part_ms: int
    # The length of an LL-HLS part, 0 for none.
    segment_ms: int
    # The length segments are cut to.
    ways: List[str]
    # `fast`, `webrtc`, `llhls` and `hls`, fastest first, as the address names them. `hls` is always there. A build without WebRTC elements leaves `fast` and `webrtc` off the watch page even when named here; `core.info` lists the `whep` feature where they work.

class ProgramTookEvent(TypedDict, total=False):
    at_running_time_ms: int
    duration_ms: int
    scene: Optional[str]
    source: Optional[str]
    transition: str
    transition_id: int

class ScenePatchEvent(TypedDict, total=False):
    added: List[Dict[str, Any]]
    client_seq: Optional[int]
    # The client's own sequence number, from the `seq` on the command, so a drag discards echoes of moves it has already drawn past.
    label: Optional[str]
    removed: List[str]
    scope: Literal['document']
    seq: int
    source_client: Optional[str]
    # Who asked for the change, so a client suppresses the echo of its own edits.
    updated: List[Dict[str, Any]]

class PreviewChangedEvent(TypedDict, total=False):
    scene: Optional[str]

class SourceStateEvent(TypedDict, total=False):
    detail: Optional[str]
    source: str
    state: SourceState

class SourceEndedEvent(TypedDict, total=False):
    at_end: Literal['repeat', 'hold', 'leave']
    source: str

class SourceBackupOnEvent(TypedDict, total=False):
    backup: str
    # The source drawn in its place.
    lost_ms: int
    # How long it had been without a picture.
    source: str
    # The source that went down.
    transition: str

class SourceBackupOffEvent(TypedDict, total=False):
    backup: str
    reason: Literal['returned', 'operator', 'cleared', 'backup_down']
    source: str

class SourcePositionEvent(TypedDict, total=False):
    duration_ms: Optional[int]
    position_ms: int
    source: str

class OutputStateEvent(TypedDict, total=False):
    output: str
    reconnects: int
    state: OutputState

class AdbreakChangedEvent(TypedDict, total=False):
    ad: Union[AdStatus, None]

class UiChangedEvent(TypedDict, total=False):
    ui: UiDefaults

class HookBlockedEvent(TypedDict, total=False):
    hook: str
    # The hook name, for example take.before.
    plugin: str
    # The plugin that owns it, or the URL or command when it came from [[hooks]] in the config.
    reason: str
    # What went wrong and what to do about it.

class MediaChangedEvent(TypedDict, total=False):
    conversion: Any
    name: str

class ChannelChangedEvent(TypedDict, total=False):
    channel: Channel

class ChannelRemovedEvent(TypedDict, total=False):
    id: str

ChannelRefusedEvent = TypedDict("ChannelRefusedEvent", {
    "from": "str",
    "id": "str",
    "stream": "str",
    "why": "str",
}, total=False)

class AlertEvent(TypedDict, total=False):
    action: ErrorAction
    message: str
    severity: Severity2

class TelemetryEvent(TypedDict, total=False):
    black: float
    # fraction of the picture at or below black, 0 to 1
    freeze: bool
    lufs_i: Optional[float]
    lufs_s: Optional[float]
    # short term loudness over three seconds, approximated from the programme meter
    shot: float
    # how much the picture changed since the last frame, 0 to 1
    silence: bool
    sources: Dict[str, Any]
    # source id to 1 when it is live and 0 otherwise
    ts: int
    # milliseconds since the Unix epoch

class SetupChangedEvent(TypedDict, total=False):
    setup: SetupStatus

class FeedFailedEvent(TypedDict, total=False):
    binding: Optional[str]
    # The binding, when it was a write that failed.
    error: str
    # What went wrong and what to do about it. Never carries a header value.
    failures: int
    id: str
    # The feed.

class FeedRecoveredEvent(TypedDict, total=False):
    binding: Optional[str]
    # The binding, when it was a write that failed.
    failures: int
    id: str
    # The feed.

class FxAssignedEvent(TypedDict, total=False):
    assigned: FxAssignments

# What Preview holds after a Take. See the module.
AfterTake = Literal['same', 'swap']

# What an alarm is about.
AlarmKind = Literal['no-input', 'stall', 'black', 'freeze', 'silence', 'cc-errors', 'loss', 'output-failed', 'governor-refused', 'shed', 'memory']

# The nine alignment keywords, used to place content inside its frame.
Align = Literal['top-left', 'top-center', 'top-right', 'center-left', 'center', 'center-right', 'bottom-left', 'bottom-center', 'bottom-right']

AudioCodec = Literal['aac', 'opus', 'mp3', 'ac3', 'pcm', 'other']

# OBS's blend enum, so an import carries across unchanged.
Blend = Literal['normal', 'add', 'screen', 'multiply', 'lighten', 'darken', 'subtract']

# How the bytes leave. Decides which codecs are allowed: FLV carries H.264 (and HEVC and AV1 in enhanced RTMP), WebRTC wants VP8, VP9, H.264 or AV1.
Container = Literal['flv', 'mpeg-ts', 'mp4-fragmented', 'mkv', 'hls', 'll-hls', 'dash', 'rtp', 'webrtc']

ConversionPhase = Literal['running', 'done', 'failed']

# Copied as it arrives, or converted.
DestinationMode = Literal['copy', 'transcode']

# Which of the three a channel has.
FeedKind = Literal['programme', 'encoder', 'pull']

# The one word [`GpuPick`] takes.
GpuWord = Literal['auto']

ItemEdge = Literal['left', 'right', 'top', 'bottom']

ItemTransitionKind = Literal['cut', 'fade', 'slide', 'zoom', 'wipe', 'hold']

# A mouse button.
PageButton = Literal['left', 'middle', 'right']

ResponseFormat = Literal['concise', 'detailed']

# What a token may reach. Ordered: `admin` implies `operate` implies `read`. `Plugin` is the exception and sits below the ladder on purpose. It is what a plugin's own per instance token carries, and it grants exactly one thing: calling that plugin's own tools. It implies no reading and no operating, so a plugin that tries `program.take` is refused with -32002, which is what 04 section 8 asks for. Which plugin a token belongs to is `Token::plugin`, beside the scope rather than inside it, so `Scope` stays `Copy` and the method table stays a table of constants.
Scope = Literal['plugin', 'read', 'operate', 'admin']

# For the user, in their home folder, or for one project folder.
SetupScope = Literal['user', 'project']

TaskState = Literal['running', 'completed', 'failed', 'cancelled']

# Which sound tracks a rendition converts.
Tracks = Literal['first', 'all']

# What a write does to a file.
Action = Literal['create', 'merge', 'update', 'unchanged']

# What pressing the button does.
ActionKind = Literal['set-config', 'install-plugin', 'enable-plugin', 'open', 'retry', 'restart', 'setup', 'copy']

# `ext.agent`. `true` takes the default thresholds; an object moves them.
AgentExt = Union[bool, Dict[str, Any]]

# The agent tools this mixer knows how to set up.
AgentTool = Union[Literal['claude', 'opencode', 'pi', 'codex', 'gemini', 'cursor', 'vscode'], Literal['other']]

# When a change to a key takes effect.
Applies = Literal['live', 'next_source', 'restart']

# Whether the item's source is heard. A source is audible when any live item of it says so, which is OBS's behaviour and changes no pad topology.
Audio = Literal['follow', 'always', 'never']

# Where a source with a backup stands.
BackupPhase = Literal['ready', 'lost', 'on_backup', 'returning', 'main_back']

# Where a binding writes. One of three shapes.
BindingTarget = Dict[str, Any]

# How media crosses between a node and the core.
BridgeTransport = Literal['rtp', 'srt', 'whip']

# A way a publisher reaches a channel. RTMPS is `Rtmps`, set apart because it has a port of its own.
ChannelProtocol = Literal['rtmp', 'srt', 'whip']

# Whether destructive calls need a confirm round trip first.
ConfirmPolicy = Literal['none', 'required']

# Whether an interlaced picture is made progressive.
Deinterlace = Union[Literal['off', 'on'], Literal['auto']]

# How a deinterlace makes the lines of the field it does not have.
DeinterlaceMethod = Literal['yadif', 'greedyh', 'linear']

# What an imported `transcoder deinterlace=false` does.
DeinterlaceMode = Literal['auto', 'file']

# Where a destination has got to.
DestinationState = Literal['off', 'waiting', 'connecting', 'live', 'reconnecting', 'failed']

# What an imported `transcoder deviceid=N` does.
DeviceIdMode = Literal['spread', 'file']

# Where a rendition's picture is encoded, when it must be one or the other.
EncoderPick = Literal['gpu', 'cpu']

# How the body is read. `auto` decides from the content type and the first byte; `sse` reads an `http(s)` address as a Server-Sent Events stream.
FeedFormat = Union[Literal['auto', 'json'], Literal['rss'], Literal['csv'], Literal['text'], Literal['sse']]

# The three ways a channel is fed, as `channel.add` and `channel.set` take them: `{"kind": "programme"}`, `{"kind": "encoder"}` or `{"kind": "pull", "url": "rtmp://..."}`.
FeedRequest = Dict[str, Any]

# How the feed is doing.
FeedState = Literal['live', 'waiting', 'connecting', 'reconnecting', 'off']

# Where a feed is.
FeedState2 = Union[Literal['paused'], Literal['starting'], Literal['ok'], Literal['failing']]

# What a field holds.
FieldType = Literal['text', 'color', 'image']

# How a picture goes into a size of another shape.
Fit = Literal['pad', 'crop', 'stretch']

# How content fills its frame. SVG's vocabulary, which replaces OBS's seven bounds types and maps onto `sizing-policy` on a `glvideomixer` pad.
Fit2 = Literal['none', 'contain', 'cover', 'stretch', 'fit-width', 'fit-height', 'max']

# Content on the wire. The same four shapes as the tree, except that a group names no children: they are records whose parent is the group.
FlatContent = Dict[str, Any]

# How a clip is put over the picture.
FxBlend = Literal['normal', 'screen', 'add', 'luma']

# What a file is, which decides how it is drawn.
FxKind = Literal['stinger', 'overlay', 'matte', 'shader']

# What an item is, which decides how it is drawn and how it is added.
GalleryKind = Literal['template', 'image', 'clip', 'html', 'ograf', 'ticker', 'text', 'set', 'transition', 'effect']

# Which NVIDIA GPU a rendition's decode, scale and encode run on: a CUDA device index (0 is the first card), or `"auto"`, the card with the least work when the channel starts. All three steps stay on that one card, so a picture never crosses from one card's memory to another's.
GpuPick = Union[int, GpuWord]

# Where a guest is.
GuestState = Literal['invited', 'joining', 'live', 'gone']

# The one word a monitoring wall colours a row by.
HealthState = Literal['ok', 'warning', 'alarm', 'off']

# A UUID in the hyphenated form. Minted ids are version 7 (time ordered); ids derived from a layout are version 8.
Id = str

# How a publisher gives its key.
KeyMode = Literal['query', 'stream']

# Where on the watch page a link's button sits.
LinkPlace = Literal['below', 'over']

# Which point `replay.mark` sets.
MarkPoint = Literal['in', 'out']

# Why a source is not running.
MissingWhy = Literal['failed', 'not_started', 'removed', 'unknown']

Mode = Literal['replace', 'merge']

# `ext.multiview`. Accepts `false` to mean off, or an object.
MultiviewExt = Union[bool, Dict[str, Any]]

# Where an item came from.
Origin = Literal['shipped', 'agent', 'uploaded']

# The kinds of failure a client may want to tell apart.
OutputErrorReason = Literal['refused', 'unreachable', 'timed-out', 'not-found', 'rejected', 'closed', 'stalled', 'other']

OutputState = Union[Literal['connecting', 'live', 'reconnecting', 'failed'], Literal['stopped']]

# Where `source.page.navigate` goes.
PageAction = Union[Literal['back', 'forward', 'reload'], Literal['go']]

# One thing the operator did to the page.
PageEvent = Dict[str, Any]

# Where an instance runs: core, in-process, sidecar, or node:<name>.
Place = str

# `ext.preview`. Either `"full"`, `false`, or an object.
PreviewExt = Union[str, bool, Dict[str, Any]]

# `ext.programme`. `true`, `false`, or an object.
ProgrammeExt = Union[bool, Dict[str, Any]]

# What an output asks for: a whole request, or a preset by id. A request's `id` is replaced by the output's own id (a ladder's rungs get `<output>-<rung>`), so a client may send any slug there.
RenditionChoice = Union[PresetRef, LadderRef, RenditionRequest]

# How a core that exits gets started again.
RestartHow = Literal['supervised', 'none']

# How the programme goes back to a source that came back.
ReturnMode = Literal['auto', 'manual']

# What an account may do. The same ladder as a token's scopes, in the words a person picking one for a colleague would use.
Role = Literal['view', 'operate', 'admin']

# Where a piece stands.
SetupState = Literal['ready', 'missing', 'running', 'failed', 'unavailable']

# How much the reader should care.
Severity = Literal['error', 'warning', 'info']

Severity2 = Union[Literal['info', 'warning', 'error'], Literal['critical']]

# What a new show starts from.
ShowFrom = Union[str, Dict[str, Any]]

# Where a show is in its life.
ShowState = Literal['starting', 'running', 'stopped', 'failed']

# What a show does to make its outputs, which is what its load pays for.
ShowWork = Literal['mix', 'transcode', 'copy']

# The shape a source's picture is shown at.
SourceAspect = Literal['auto', '16:9', '4:3']

SourceState = Literal['connecting', 'live', 'stalled', 'failed']

# `ext.telemetry`. Accepts `false` to mean off, `true` for the default rate, or an object naming it.
TelemetryExt = Union[bool, Dict[str, Any]]

# What a template is written in.
TemplateFormat = Literal['svg', 'html']

# Where a template comes from.
TemplateOrigin = Literal['pack', 'library']

# A name, or an object.
Transition = Union[str, TransitionRequest]

VideoCodec = Union[Literal['h264', 'h265', 'av1', 'vp8', 'vp9', 'mpeg2', 'prores'], Literal['other']]

# Where an item sits on the canvas when it is placed.
Zone = Literal['full', 'lower-third', 'bug', 'top', 'bottom', 'center', 'overlay']

METHODS = (
    {"name": "account.change_password", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/account/change_password"), "summary": "Change the signed in person's own password, given the current one. Every other session of theirs ends; this one stays signed in. A token has no password and is refused."},
    {"name": "account.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/account"), "summary": 'Who this call is signed in as: the account and its role for a sign in, or that it is a token. Also whether this mixer has accounts at all.'},
    {"name": "adbreak.end", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/adbreak/end"), "summary": 'Cut a running ad short, or disarm one that is scheduled.'},
    {"name": "adbreak.start", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/adbreak/start"), "summary": 'Interrupt the programme with a clip, then rejoin live when it ends.'},
    {"name": "agent.setup", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/agent/setup"), "summary": "Set an AI agent tool up to use this mixer: its MCP config gets one entry, godwinmix, that runs this mixer's own executable, and its skills folder gets the GodwinMix skills. Other entries are kept and a changed file is copied aside first. dry_run answers every file it would write. The answer says how to start the tool and a first thing to ask it."},
    {"name": "agent.state", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/agent/state"), "summary": "The compact document written for agents: the programme, each source's state and a motion score saying how much its picture is changing."},
    {"name": "agent.tools", "scope": "admin", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/agent/tools"), "summary": 'The AI agent tools this mixer can set up, the ones installed on its machine first, each with what was found: a command on PATH or a config folder.'},
    {"name": "audio.bus.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/audio/bus/add"), "summary": 'Add a bus beside the programme mix, live. Nothing is built for buses until the first one.'},
    {"name": "audio.bus.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/audio/bus/list"), "summary": 'The programme master, every bus with its sends, and the sources marked cue.'},
    {"name": "audio.bus.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/audio/bus/remove"), "summary": 'Take a bus out, live. Refused while an output takes its sound from it.'},
    {"name": "audio.bus.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/audio/bus/set"), "summary": 'Change a bus in place: its name, master, mute, the source a mix minus leaves out, or its sound card.'},
    {"name": "audio.cue.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/audio/cue/set"), "summary": 'Mark or clear a source for the cue bus. `solo` clears every other mark first.'},
    {"name": "audio.device.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/audio/device/list"), "summary": "The sound outputs on the mixer's machine that a bus can play on."},
    {"name": "audio.master.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/audio/master/set"), "summary": "Move the programme's master fader or mute. Only what is named moves."},
    {"name": "audio.send.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/audio/send/set"), "summary": 'Set how much of one source goes to one bus. 0 takes it off the bus.'},
    {"name": "channel.add", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels"), "summary": 'Make a channel and its first key, which is in this answer. channel.key.reveal reads it again later. `feed` says what gives it its picture: {"kind": "programme"} for this mixer\'s programme, {"kind": "pull", "url": ...} for a stream it pulls, or an encoder publishing to it when left out.'},
    {"name": "channel.certificate.generate", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/certificate/generate"), "summary": "Make a self signed certificate for RTMPS, for this machine's addresses unless names are given. Encoders must be told to accept it; one from a certificate authority needs no such step."},
    {"name": "channel.certificate.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/certificate/set"), "summary": 'Give RTMPS a certificate: the PEM of the certificate (and its chain) and of its private key, as a certificate authority issued them. Checked before it is kept; the key is sealed and never read back.'},
    {"name": "channel.destination.add", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/destination/add"), "summary": "Send a channel's stream on to YouTube, Facebook, Twitch, an RTMP server or an SRT receiver as it arrives. Nothing is decoded or encoded. The key is write only."},
    {"name": "channel.destination.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/channels/{id}/destination/remove"), "summary": "Stop sending a channel's stream to one destination and forget it. The publisher and the other destinations are not touched."},
    {"name": "channel.destination.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/destination"), "summary": "Change one of a channel's destinations, naming only what moves: a new key, another server, which stream it sends, on or off. A key left out is kept."},
    {"name": "channel.destination.to_output", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/destination/to_output"), "summary": "Send the programme where one of a channel's destinations points, with its key and format, as a new output. The key is read inside the core and never sent back. `remove` (on unless false) takes the destination off the channel."},
    {"name": "channel.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/channels/{id}"), "summary": 'One channel.'},
    {"name": "channel.key.add", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/key/add"), "summary": 'Make another key for a channel, to give to one more person or encoder. The key is in this answer, and channel.key.reveal reads it again later.'},
    {"name": "channel.key.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/channels/{id}/key/remove"), "summary": 'Take one key back. A publisher on air with it is cut off and the next one is turned away; the other keys are untouched.'},
    {"name": "channel.key.reveal", "scope": "admin", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/key/reveal"), "summary": 'Read one key of a channel back, to give it to an encoder again. Admin only; a list shows only the last four characters. Each read is logged with who asked, never with the key.'},
    {"name": "channel.link.add", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/link/add"), "summary": "Add a link viewers can click on the channel's watch page: a label and an http or https address, shown at once unless `shown` is false, `below` the player or `over` it. Twelve at most on a channel."},
    {"name": "channel.link.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/link/list"), "summary": "A channel's viewer links, shown or hidden, in the order a viewer sees them."},
    {"name": "channel.link.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/channels/{id}/link/remove"), "summary": 'Take a viewer link off a channel for good. To take it off the page for now, set `shown` false with channel.link.set instead.'},
    {"name": "channel.link.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/link"), "summary": "Change a viewer link's label, address or place, or show or hide it with `shown`. Viewers watching now see the change within a few seconds. Only what is named moves."},
    {"name": "channel.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/channels"), "summary": "Every channel with its keys (as hints), what feeds it (this mixer's programme, an encoder, or an address it pulls) and how that is going, the address to publish to over each protocol it has on, and what is live on it; and which ingest ports are open and for which channels."},
    {"name": "channel.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/channels/{id}"), "summary": 'Remove a channel and forget its keys. Sources it made that no scene holds go with it.'},
    {"name": "channel.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/set"), "summary": 'Rename a channel, switch it on or off, or change its application name, whether its streams become sources, how its key is given, which protocols it takes (rtmp, srt, whip) or RTMPS and its port, or what feeds it (`feed`: programme, encoder, or pull with a url that is never read back). A port opens when the first channel needs it and closes when the last one stops. Only what is named moves.'},
    {"name": "channel.thumbnail", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/channels/{id}/thumbnail"), "summary": "A live channel stream's picture as a small JPEG in base64, {channel, stream, jpeg, width, height, at_ms}, or {pending: true, retry_after_ms} while the first keyframe is on its way. Keyframes only, about one a second, for ten seconds after an ask; nothing is decoded between asks. GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg serves the JPEG itself."},
    {"name": "codec.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/codecs"), "summary": 'Every codec and element in the catalogue, which of them this machine actually has, and what it would pick.'},
    {"name": "config.get", "scope": "admin", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/config"), "summary": "The mixer's settings: each key's value in the config file, its default, when a change to it takes effect, and which keys are waiting for a restart. Secrets say only whether one is set."},
    {"name": "config.reset", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/config/reset"), "summary": 'Put settings back to their defaults by taking them out of the config file. Answers like config.set.'},
    {"name": "config.schema", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/config/schema"), "summary": 'Every setting config.set takes, as one JSON Schema: type, title, description, default, range or choices, and x-gmx-applies (live, next_source or restart).'},
    {"name": "config.set", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/config/set"), "summary": 'Change settings in the config file, keeping its comments. Every value is checked first and nothing is written unless all of them fit. Live keys take effect at once; the answer says which wait for the next source or a restart.'},
    {"name": "core.api", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/core/api"), "summary": 'Every method, event and type as JSON Schema. The same document as protocol.json and `godwinmix --api-info`.'},
    {"name": "core.doctor", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/core/doctor"), "summary": 'The environment checks: GStreamer, the elements, the config, the disk and the ports. The same list `gmx doctor` prints.'},
    {"name": "core.info", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/core/info"), "summary": 'What this core is, what it can do, and where its edges are.'},
    {"name": "core.restart", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/core/restart"), "summary": 'Stop the mixer and have it started again, when something will start it again. On a supervised core (core.info restart.possible) it answers restarting: true and exits; the programme is off air until it is back. On a core started by hand it answers restarting: false, says how to restart it, and keeps running.'},
    {"name": "core.session_log", "scope": "admin", "mutating": True, "destructive": False, "rest": ("GET", "/api/v1/core/session_log"), "summary": 'The append only record of everything that happened, back as far as you ask.'},
    {"name": "core.shutdown", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/core/shutdown"), "summary": 'Stop the mixer, and with it the programme. Nothing else takes the show off air, so this is deliberately its own call.'},
    {"name": "core.startup_report", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/core/startup_report"), "summary": 'How long each stage of the start took, and what was over the 250 ms mark.'},
    {"name": "core.status", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/core/status"), "summary": 'The full state: programme, every source, every output, the multiview grid, the encoder backend and any ad break.'},
    {"name": "core.subscribe", "scope": "read", "mutating": False, "destructive": False, "rest": None, "summary": 'Subscribe to the event stream. WebSocket only: the core answers event/snapshot then deltas, ending every batch with event/flush.'},
    {"name": "device.discover", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/device/discover"), "summary": "Ask every device plugin what it can see: cameras, NDI senders, publishers. Each candidate's params are ready for source.add."},
    {"name": "feed.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/add"), "summary": 'Add a live data feed: an http(s) address polled every `interval_s` (5 s at least, 30 by default, honouring ETag and Last-Modified), a ws(s) address whose messages are read as they come, or an http(s) event stream with format sse. Header values are sealed.'},
    {"name": "feed.binding.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/binding/add"), "summary": "Bind a value in a feed to a target: a source's param by path (`params.text`, `params.items`, `params.fields.headline`), a graphic's field through its update action, or a scene parameter. It writes at once if the feed has been read, and after that only when the value changes."},
    {"name": "feed.binding.pause", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/binding/pause"), "summary": 'Stop a binding writing, or start it again with paused false. Started again, it writes what the feed holds now.'},
    {"name": "feed.binding.remove", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/binding/remove"), "summary": 'Forget a binding. What it wrote stays on air.'},
    {"name": "feed.binding.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/binding/set"), "summary": "Change a binding's selection or target. Only what is named changes, and the value is written again at once."},
    {"name": "feed.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/feed/list"), "summary": 'Every live data feed with its state (ok, failing with the reason, paused), when it was last read and last changed, and every binding with the value it last wrote.'},
    {"name": "feed.pause", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/pause"), "summary": 'Stop reading a feed, or start it again with paused false. While paused nothing is fetched and nothing is written; what was written stays on air.'},
    {"name": "feed.refresh", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/refresh"), "summary": 'Fetch a polled feed now rather than at the end of its interval. A pushed feed that is waiting to reconnect tries at once.'},
    {"name": "feed.remove", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/remove"), "summary": 'Stop and forget a feed, its sealed headers and every binding that reads it. What they wrote stays on air until something else changes it.'},
    {"name": "feed.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/feed/set"), "summary": 'Change a feed\'s address, format, interval, timeout or headers. Only what is named changes; a header value of "__secret__" keeps the stored one.'},
    {"name": "feed.test", "scope": "operate", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/feed/test"), "summary": 'Fetch a feed once and show what came back: its top keys, a cut down copy, and every path with an example. With `select` (and `template`, `limit`, `join`) it also shows what that picks and what a binding would write. A path that picks nothing is refused with where it stopped and the keys there. Nothing is stored and nothing is written.'},
    {"name": "filter.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/filters"), "summary": 'Hang a filter on one source or on the programme, live.'},
    {"name": "filter.cutout", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/filters/{id}/cutout"), "summary": 'Whether the cutouts are ready: how many are still opening their model, and so draw nothing of the camera, and how many cut the person out.'},
    {"name": "filter.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/filters"), "summary": 'Every filter in place, with what it is and where it sits.'},
    {"name": "filter.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/filters/{id}"), "summary": 'Take a filter out of the pipeline.'},
    {"name": "filter.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/filters/{id}/set"), "summary": "Change a filter's settings in place. A filter that cannot take the change while running says so rather than being restarted behind your back."},
    {"name": "fx.assign", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/fx/assign"), "summary": 'Choose the transition a take uses when it names none, for one scene or for every take.'},
    {"name": "fx.fire", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/fx/fire"), "summary": 'Play an effect over the programme once: drawn on top of whatever is on air until its clip ends.'},
    {"name": "fx.import", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/fx/import"), "summary": "Import a transition or effect from a file, a folder or a zip on the mixer's machine, measuring what it is and where it covers the picture."},
    {"name": "fx.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/fx/list"), "summary": 'The imported transitions and effects, with what each is and whether it runs on the GPU here.'},
    {"name": "fx.preview", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/fx/preview"), "summary": 'A moving preview of an item: twelve frames side by side in one JPEG, made once and kept.'},
    {"name": "fx.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/fx/remove"), "summary": 'Delete an imported item from the library. The starter set cannot be deleted.'},
    {"name": "fx.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/fx/set"), "summary": 'Change an imported item: its blend, its cut point, its length, whether it is a transition or an effect.'},
    {"name": "gallery.duplicate", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/gallery/duplicate"), "summary": 'Copy an item, shipped ones included, under a new name.'},
    {"name": "gallery.edit", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/gallery/edit"), "summary": "Change an item's name, tags, description, zone or the values it fills its fields with."},
    {"name": "gallery.export", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/gallery/export"), "summary": 'Write gallery items to one zip on the mixer, to carry a look to another mixer.'},
    {"name": "gallery.import", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/gallery/import"), "summary": 'Take files into the gallery: a gallery zip, an SVG, an HTML page or folder, an OGraf package, a picture or a clip. Each is checked; refused ones say why and how to fix them.'},
    {"name": "gallery.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/gallery/list"), "summary": 'The Graphics gallery: every lower third, background, ticker, bug, title card, page, clip and virtual set, made here or shipped, with what each is and where it goes.'},
    {"name": "gallery.place", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/gallery/place"), "summary": 'Add a gallery item to a scene in its zone (a lower third low on the left, a background under everything, a bug in the corner), hidden until gallery.show. A set becomes a new scene.'},
    {"name": "gallery.preview", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/gallery/preview"), "summary": 'A picture of a gallery item as it would land on the canvas, transparent parts over a checkerboard, drawn on demand.'},
    {"name": "gallery.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/gallery/remove"), "summary": 'Delete a saved item and its files. Refused while a source shows it.'},
    {"name": "gallery.save", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/gallery/save"), "summary": 'Save a graphic of any kind into the gallery with a name, tags and a description: an SVG template, an HTML page, a picture or clip, a ticker or text, or a virtual set.'},
    {"name": "gallery.show", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/gallery/show"), "summary": 'Show a placed gallery item on air, or hide it, taking its scene when that scene is not on air. For a set, take its scene.'},
    {"name": "governor.calibrate", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/governor/calibrate"), "summary": "Measure this machine's encoders again, in the background, a few seconds of every core. Refused while anything is on air unless `confirm` is true."},
    {"name": "governor.status", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/governor/status"), "summary": 'The resource governor: when this machine was measured, what is in use and free on the CPU and each GPU encoder, and what was shed to keep the programme whole.'},
    {"name": "gpu.rebalance", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/gpu/rebalance"), "summary": 'Even the NVIDIA cards out: move the fewest channels placed by gpu auto from the busiest card to the idlest, by the work the governor holds on each. A channel placed by auto stays on its card while it runs, so this is the only thing that moves one, and each move restarts its encode. only limits it to some shows or channels; dry_run answers the moves and makes none. A station answers it.'},
    {"name": "gpu.status", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/gpu/status"), "summary": 'Every NVIDIA GPU on this machine: encoder, decoder and 3D use, video memory, encoder sessions, temperature, power and clocks, now and over the last two minutes, and from a station the shows and channels converting on each. Read once a second from NVML or nvidia-smi while a client keeps asking, and not at all otherwise. No GPUs, and a note, on a machine without one.'},
    {"name": "guest.invite.create", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/guest/invite/create"), "summary": "Invite a guest: a link with a key of its own that publishes only this guest's camera and microphone, as the source guest-<id>, and plays only this guest's return, the programme picture with everyone's sound but theirs. Answers the link and a QR code. It lasts a day unless expires_in_secs says otherwise."},
    {"name": "guest.invite.link", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/guest/invite/link"), "summary": "An invite's link and QR code again, to copy or show."},
    {"name": "guest.invite.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/guest/invite/list"), "summary": "Every invite, without its key: the guest's name, when it runs out, whether they are invited, joining, live or gone, their source and return bus, and talkback."},
    {"name": "guest.invite.revoke", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/guest/invite/revoke"), "summary": "Take an invite back. The guest's stream and return end at once, their source leaves every scene, and the link lets nobody in again."},
    {"name": "guest.talkback.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/guest/talkback/set"), "summary": 'Talk to one guest, or every guest that has joined, off air: on adds the talkback source to their return, off takes it out. The talkback source is kept muted on the programme. source picks another input to talk with.'},
    {"name": "headend.channel.add", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/headend/channel/add"), "summary": "Add channels: each a direct show with its input (UDP or RTP multicast or unicast MPEG-TS with a program, SRT, RTMP, RTSP, HLS or a file, and a backup), a profile (copy, a built in or saved one, or custom), its HLS output and any pushes. Checked and priced by show.add_many's dry run first; with dry_run nothing is made. Kept by the station across restarts."},
    {"name": "headend.channel.bulk", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/headend/channel/bulk"), "summary": 'The same change to many channels at once: a profile (or custom settings), enabled, or the network card every multicast input joins on.'},
    {"name": "headend.channel.follow", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/headend/channel/follow"), "summary": 'Give channels taken over from the followed Flussonic config back to it: the station stops keeping them and runs them as the file says.'},
    {"name": "headend.channel.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/headend/channel/list"), "summary": 'Every headend channel: the ones the station keeps (set up here, or imported), then the streams of the Flussonic config it follows, each with its input, profile, HLS settings, outputs and the show it runs as. Also every transcode profile, built in and saved, and the video encoders this machine has.'},
    {"name": "headend.channel.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/headend/channel/remove"), "summary": 'Remove channels and their shows. A stream of the followed Flussonic config is hidden from it, not deleted from the file; headend.channel.follow brings it back.'},
    {"name": "headend.channel.update", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/headend/channel/update"), "summary": "Replace one channel whole. Only a change of input, profile or outputs makes its show again; a title or enabled moves in place. A stream of the followed Flussonic config is taken over: the station keeps it from then on and the file's later edits to it are not applied until headend.channel.follow."},
    {"name": "headend.export", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/headend/export"), "summary": "The channels the station keeps, written in Flussonic's config language, with a note for each setting Flussonic has no word for."},
    {"name": "headend.import", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/headend/import"), "summary": "Make a Flussonic config into headend channels the station keeps, one per stream, each a show without compositing with its input, one HLS output and the transcoder line as its rendition, editable afterwards like any channel set up here. Takes the config's text or a path on the station's machine. A dry run, the default, answers the report (every stream, every line not carried, what the shows would cost) and makes nothing."},
    {"name": "headend.profile.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/headend/profile/remove"), "summary": 'Remove a saved profile. One some channel takes is refused unless move_to names the profile those channels take instead.'},
    {"name": "headend.profile.save", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/headend/profile/save"), "summary": 'Save a transcode profile (codec, size and fit, bitrate, keyframes, deinterlace, the encoder on the GPU or the CPU, sound codec, bitrate and tracks), new or changed. Every channel that takes it follows the change.'},
    {"name": "headend.scan", "scope": "admin", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/headend/scan"), "summary": "Listen to a multiplex (a multicast group and port, and the card) for a few seconds and list its programs: number, name and provider from the SDT, the PMT's streams, and the picture size, frame rate, sound codecs, channels and languages each one sent. Then add the ones wanted with headend.channel.add."},
    {"name": "headend.status", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/headend/status"), "summary": "Whether this station follows a Flussonic config, which file, where Flussonic's URLs and API answer, and how many of its streams run as shows."},
    {"name": "hls.sign", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/hls/sign"), "summary": 'A viewer link to one HLS output that stops working after a time, and can be held to one address.'},
    {"name": "log.gst", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/log/gst"), "summary": "Raise GStreamer's own debug categories for a while, then let them fall back on their own."},
    {"name": "log.levels", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/log/levels"), "summary": 'Every log level override in force, and the GStreamer categories still raised.'},
    {"name": "log.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/log/set"), "summary": "Change one instance's or one module's log level while the mixer runs."},
    {"name": "lut.import", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/lut/import"), "summary": "Import a .cube, .3dl or PNG LUT from the mixer's machine or the media library into the LUT library."},
    {"name": "lut.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/lut/list"), "summary": 'Every LUT the mixer has (camera conversions, built in looks, imported ones) and the saved presets.'},
    {"name": "lut.preset.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/lut/preset/remove"), "summary": 'Delete a saved preset.'},
    {"name": "lut.preset.save", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/lut/preset/save"), "summary": 'Save a look under a name: a LUT, how much of it, and a colour correction before it.'},
    {"name": "lut.preview", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/lut/preview"), "summary": 'Small JPEG pictures of looks on a source, or on a test card, for a picker.'},
    {"name": "lut.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/lut/remove"), "summary": 'Delete an imported LUT. The built in ones cannot be deleted.'},
    {"name": "machine.status", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/machine/status"), "summary": 'The machine itself: its name, cores, CPU use of every process, memory, how long it and this process have been up, and its load average.'},
    {"name": "media.convert", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/media/{id}/convert"), "summary": 'Transcode a library file to a web safe copy, in the background.'},
    {"name": "media.folder.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/media/folder/add"), "summary": 'Make a folder in the media library, inside another when the name has a / in it.'},
    {"name": "media.folder.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/media/folder/list"), "summary": 'Every folder in the media library with how many files are in it, and every tag in use.'},
    {"name": "media.folder.move", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/media/folder/move"), "summary": 'Rename a media folder, move it into another folder or to the top, or both. Sources using its files follow.'},
    {"name": "media.folder.remove", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/media/folder/remove"), "summary": 'Remove a media folder, moving what is in it up a level or to the top first. No file is deleted.'},
    {"name": "media.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/media"), "summary": 'The clips in the library, with durations, whether each has audio, its folder and its tags. Narrow it by folder, tag or words.'},
    {"name": "media.move", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/media/{id}/move"), "summary": 'Move library files into another folder, or rename one, on disk. Sources using them follow.'},
    {"name": "media.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/media/{id}"), "summary": 'Delete a library file and its converted copy. Refused while it is a live source.'},
    {"name": "media.tag", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/media/{id}/tag"), "summary": 'Change the tags of one library file or several: replace them, add some, or take some off.'},
    {"name": "media.upload", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/media/upload"), "summary": 'Stream a file into the library. HTTP only: the body is the file.'},
    {"name": "network.share", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/network/share"), "summary": 'Let phones and other computers on the same network reach this mixer (enabled: true), or keep it to this computer (false). The address is fixed while the mixer runs, so this restarts it on the same port and the programme is off air for a few seconds: under the desktop app, or under a supervisor when the address comes from the config file. Otherwise it answers restarting: false and says why. Refused on a mixer with no control token.'},
    {"name": "node.discover", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/nodes/{id}/discover"), "summary": 'Look for nodes on the local network over mDNS. A network without multicast finds nothing and the [nodes] table in the config is the way there.'},
    {"name": "node.enrol", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/nodes/{id}/enrol"), "summary": 'Mint a one time enrolment token for a node. The answer carries the command to run on the other machine. The token is good for one enrolment and expires.'},
    {"name": "node.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/nodes/{id}"), "summary": 'One node: its clock offset, how long since its last heartbeat, the plugins it has, and the instances it is hosting.'},
    {"name": "node.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/nodes"), "summary": 'Every node this core knows about: the ones connected now, the ones that have gone quiet, and the ones the config expects that have never dialled in.'},
    {"name": "node.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/nodes/{id}"), "summary": 'Forget a node. Its bridge is closed, every token minted for a plugin on it is revoked, and its certificate stops working. Sources placed on it go to the slate until they are moved or the node enrols again.'},
    {"name": "output.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/outputs"), "summary": 'Send the programme to another destination. The encoder is shared, so adding one costs nothing on air.'},
    {"name": "output.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/outputs/{id}"), "summary": 'One destination.'},
    {"name": "output.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/outputs"), "summary": 'Every destination, with its state, reconnect count and how much is buffered.'},
    {"name": "output.reconnect", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/outputs/{id}/reconnect"), "summary": "Drop and re-establish one destination's connection now, without waiting for its reconnect policy."},
    {"name": "output.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/outputs/{id}"), "summary": 'Stop sending to a destination and forget it. Other outputs are unaffected.'},
    {"name": "output.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/outputs/{id}/set"), "summary": 'Change a destination in place: a new address with a new stream key, a new reconnect policy, a deeper outage buffer. The address is write only, so a client that only wants the buffer never has to hold the key.'},
    {"name": "output.start", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/outputs/{id}/start"), "summary": 'Send to a stopped destination again, with the address and key it kept.'},
    {"name": "output.stop", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/outputs/{id}/stop"), "summary": 'Stop sending the programme to one destination and keep it, address, key and all, for output.start. Viewers on that platform see the stream end.'},
    {"name": "path.create", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/path/create"), "summary": 'Make one new folder inside a folder path.list shows, and list it. A folder that is already there is listed rather than refused.'},
    {"name": "path.list", "scope": "operate", "mutating": True, "destructive": False, "rest": ("GET", "/api/v1/path/list"), "summary": "The folders in one folder on the mixer, on any drive, and whether each is writable, for a folder picker. The roots offer home, the mixer's own folders and each drive or mounted volume. Files and hidden folders are never shown."},
    {"name": "pipeline.clock", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/pipeline/clock"), "summary": 'The clock every pipeline is running against, and how far each one has got.'},
    {"name": "pipeline.dot", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/pipeline/dot"), "summary": 'One pipeline as a graphviz graph: every element, every pad and the caps negotiated between them.'},
    {"name": "pipeline.latency", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/pipeline/latency"), "summary": 'How much delay one pipeline is carrying, and which stage put it there.'},
    {"name": "pipeline.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/pipeline/list"), "summary": 'Every pipeline running right now, by the name the other pipeline methods accept.'},
    {"name": "pipeline.queues", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/pipeline/queues"), "summary": 'Every queue in one pipeline with how full it is, fullest first. A queue that stays full is where the trouble is.'},
    {"name": "plugin.add", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/plugins"), "summary": 'Install a plugin, while live, from any source form: a GitHub release (owner/repo), a git URL, cargo:, npm:, pypi:, a local directory, or a bare name looked up in the marketplaces this mixer knows. The signature and the api level are checked before anything is copied.'},
    {"name": "plugin.describe", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/plugins/{id}/describe"), "summary": 'One plugin in full: its manifest, the settings schema of every provide, and the description from each SKILL.md.'},
    {"name": "plugin.disable", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/plugins/{id}/disable"), "summary": 'Turn a plugin off without uninstalling it. It registers nothing and runs no process until it is enabled again.'},
    {"name": "plugin.enable", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/plugins/{id}/enable"), "summary": 'Turn a plugin back on. It registers what it declares and its instances start.'},
    {"name": "plugin.gallery", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/plugins/gallery"), "summary": 'Every plugin the marketplaces list, once each, with its pictures, stars, downloads and tier, whether it is installed here, and whether it runs on this machine. Install one by passing its `install` to plugin.add. The community index is read by default; a copy younger than ten minutes is used as it is, and the last copy is used when the network is not there.'},
    {"name": "plugin.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/plugins"), "summary": 'Every plugin installed, with what it provides and what each running instance is costing in cpu, memory, latency, dropped buffers and restarts.'},
    {"name": "plugin.reload", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/plugins/{id}/reload"), "summary": "Read a plugin's directory again and swap its running instances one at a time, with the freeze frame covering each."},
    {"name": "plugin.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/plugins/{id}"), "summary": 'Uninstall a plugin and unwind everything it registered: its provides, its tools, its panels, its hooks and its discovery matchers.'},
    {"name": "plugin.search", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/plugins/search"), "summary": 'Search every marketplace this mixer knows for a plugin, by name, description or kind. Answers what `gmx plugin add <name>` would install.'},
    {"name": "plugin.settings.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/plugins/{id}/settings"), "summary": "A plugin's settings as they stand, with its schema beside them."},
    {"name": "plugin.settings.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/plugins/{id}/settings"), "summary": "Change a plugin's settings. A plugin that cannot take a change while running says so rather than being restarted behind your back."},
    {"name": "plugin.stats", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/plugins/{id}/stats"), "summary": 'Per instance cpu, memory, media latency, dropped buffers and restarts, refreshed once a second.'},
    {"name": "plugin.update", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/plugins/{id}/update"), "summary": 'Fetch a newer build of a plugin, install it beside the one that is running, and prove it starts. A build that does not answer `initialize` within ten seconds is rolled back and the plugin that was working stays working.'},
    {"name": "presence.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/presence/list"), "summary": 'Every client connected to /rpc: its client id, token, label, device, the scene it says it is editing and when it connected. `you` marks the caller.'},
    {"name": "presence.set", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/presence/set"), "summary": 'Tell everybody else which scene this connection is editing, or none, and optionally a name for the device. Changes nothing on air.'},
    {"name": "preset.apply", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/preset/apply"), "summary": 'Put a preset on this core: its config, its scenes, its layout, its theme and its gallery mode. Pass dry_run to get the plan and write nothing.'},
    {"name": "preset.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/preset/list"), "summary": 'Every preset this core can apply: the six built in, plus anything installed beside the binary or under ~/.godwinmix/presets.'},
    {"name": "preset.save", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/preset/save"), "summary": "Turn this core's working setup into a preset directory somebody else can apply. Stream keys and the control token are replaced with placeholders."},
    {"name": "preview.close", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/preview/close"), "summary": 'Give up a raw frame socket. The socket goes when the last holder closes it.'},
    {"name": "preview.open", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/preview/open"), "summary": 'Open a raw frame socket on this machine for a source or the programme, and answer with its path. No encode anywhere: a client on the same host reads the frames the mixer already has. Close it with preview.close.'},
    {"name": "program.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/program"), "summary": 'What is on air, the programme running time, and what revert would go back to.'},
    {"name": "program.golive", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/program/golive"), "summary": 'One call to put a web page on air: add the page, add the destination, and take the page as soon as it renders.'},
    {"name": "program.history", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/program/history"), "summary": 'The last hundred takes, newest first, with the token that asked for each.'},
    {"name": "program.key.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/program/key/list"), "summary": 'The downstream keys on air, bottom first.'},
    {"name": "program.key.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/program/key/set"), "summary": 'Put a scene on air as a downstream key, above whatever is taken, or take it off.'},
    {"name": "program.revert", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/program/revert"), "summary": 'Take back to the shot before this one.'},
    {"name": "program.take", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/program/take"), "summary": 'Put a scene or a source on programme. The cut is instant and the outgoing stream is not disturbed.'},
    {"name": "program.thumbnail", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/program/thumbnail"), "summary": 'What is on air as a small JPEG in base64, {jpeg, width, height, at_ms}, or {pending: true} while the first picture is on its way. An ask keeps one picture a second coming for ten seconds; nothing runs between asks.'},
    {"name": "program.transitions", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/program/transitions"), "summary": "Every transition a take may name on this core, with the params each reads, and what an item's enter and exit may be."},
    {"name": "project.export", "scope": "admin", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/project/export"), "summary": "This mixer as one project file: settings, sources, outputs and renditions, channels, scenes, the page's layout, and its clips by name and size. Keys only with include_secrets."},
    {"name": "project.import", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/project/import"), "summary": "Open a project file: answers with what it would change (dry_run is true unless false is sent), then replaces this mixer's setup or merges beside it. Says which settings wait for a restart."},
    {"name": "prompter.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/prompter"), "summary": "The prompter now: the script on it, its rows and markers, the position at at_ms on the mixer's clock, the speed in rows a second, whether it plays, and the look."},
    {"name": "prompter.load", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/prompter/load"), "summary": 'Put a script on the prompter, at the top and paused unless play is true.'},
    {"name": "prompter.pause", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/prompter/pause"), "summary": 'Stop the prompter where it is.'},
    {"name": "prompter.play", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/prompter/play"), "summary": 'Start the prompter scrolling, at speed when given. From the end it starts again at the top.'},
    {"name": "prompter.rows", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/prompter/rows"), "summary": 'The script on the prompter broken into rows at line_chars, the unit every position is counted in. A screen asks again when updated_ms or line_chars changes.'},
    {"name": "prompter.script.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/prompter/script/get"), "summary": 'One prompter script with its text.'},
    {"name": "prompter.script.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/prompter/script/list"), "summary": 'Every prompter script kept on the station, with its title, size and markers, and which one is on the prompter. Without the text.'},
    {"name": "prompter.script.remove", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/prompter/script/remove"), "summary": 'Forget a prompter script. When it is on the prompter the screens go empty.'},
    {"name": "prompter.script.save", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/prompter/script/save"), "summary": 'Make a prompter script or replace the one with the same id. A line starting with # is a marker; *word* is italic and **word** bold. Saving the script on the prompter changes every screen at once and keeps the place.'},
    {"name": "prompter.seek", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/prompter/seek"), "summary": 'Move the prompter: to a row, to a fraction of the way through, to a marker by name or number, a number of markers on or back (step), or a number of rows (by).'},
    {"name": "prompter.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/prompter/set"), "summary": 'Change how the text looks on every screen: line_chars (the text size, as characters a row), margin, mirror and the cue line. Only what is named changes.'},
    {"name": "prompter.speed", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/prompter/speed"), "summary": 'Set the speed in rows a second (speed), or change it (by). Negative scrolls back. The screens carry on from where they are, so it can be sent as often as wanted.'},
    {"name": "rendition.plan", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/rendition/plan"), "summary": 'What the planner built for every output that asked for a rendition: each node, what it serves, which encoder and why, and the totals.'},
    {"name": "rendition.presets", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/rendition/presets"), "summary": 'Every rendition preset, priced on this machine by the governor. One this machine cannot make says so, with why.'},
    {"name": "replay.event.delete", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/replay/event/delete"), "summary": 'Forget a replay event. The recording it pointed at is not touched.'},
    {"name": "replay.event.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/replay/event/list"), "summary": 'Every replay event, oldest first.'},
    {"name": "replay.event.rename", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/replay/event/rename"), "summary": 'Give a replay event a name.'},
    {"name": "replay.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/replay"), "summary": "Whether replay is on, each angle's buffer depth and size, and every event."},
    {"name": "replay.mark", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/replay/mark"), "summary": 'Set an in point (now, or `seconds` ago) or an out point, or make an event of the last `seconds`.'},
    {"name": "replay.play", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/replay/play"), "summary": 'Play an event, or the last seconds of an angle, on a replay source, added if it is not there.'},
    {"name": "replay.save", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/replay/save"), "summary": 'Write an event, or the whole buffer of one angle, to an MP4 in the media folder, without encoding it again.'},
    {"name": "replay.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/replay/set"), "summary": "Change a playing replay's angle or speed, from the frame it is on."},
    {"name": "replay.start", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/replay/start"), "summary": 'Record these angles, each the last `seconds`. Called again, it changes them in place.'},
    {"name": "replay.stop", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/replay/stop"), "summary": 'Stop recording, free every buffer and forget every event.'},
    {"name": "scene.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes"), "summary": 'Make an empty scene, or one built from a set of sources.'},
    {"name": "scene.apply_graphic", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/apply_graphic"), "summary": 'Fill a graphic that is on a scene, by field name, and optionally play it on or take it off. Answers with the records and, if asked, a still.'},
    {"name": "scene.apply_layout", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/apply_layout"), "summary": 'Apply a layout, making a scene or reshaping one that exists. Applying onto an existing scene keeps the item ids, so the change is a ramp and not a cut.'},
    {"name": "scene.create_from", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/create_from"), "summary": 'A scene from a set of sources, laid out by the built in layout for that count (full, two-box, three-box, quad, then a grid) or by a named one. Pictures from the media library become sources, and a keyed layout such as virtual-set guesses its key colour from the camera.'},
    {"name": "scene.duplicate", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/{id}/duplicate"), "summary": 'A copy of a scene with new ids throughout, so editing the copy cannot touch the original.'},
    {"name": "scene.edit.apply", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/edit/apply"), "summary": 'Write a draft back into the live document. Refused, with what changed and who changed it, when somebody changed the scene after the draft was taken; force: true applies it anyway.'},
    {"name": "scene.edit.begin", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/edit/begin"), "summary": 'Take a working copy of a scene. Editing is off air by default: the draft is written back on the next take of that scene, or when you apply it.'},
    {"name": "scene.edit.discard", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/edit/discard"), "summary": 'Throw a draft away. The live document is untouched.'},
    {"name": "scene.export", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/export"), "summary": 'The whole collection: as JSON, or as a zip bundle carrying its assets with a hash each, which is what you send somebody.'},
    {"name": "scene.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/{id}"), "summary": 'One scene: its records and where every item actually lands on the canvas.'},
    {"name": "scene.graphic.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/graphic/list"), "summary": 'Every graphic template this core can place, with what each one takes.'},
    {"name": "scene.history.mark", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/history/mark"), "summary": 'Group the changes that follow into one undo step, until the next mark. This is what makes a drag of forty moves one Ctrl+Z.'},
    {"name": "scene.import", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/import"), "summary": 'Read a collection bundle, a zip or the directory it unpacks to, and add its scenes to this one. Answers with a relink report for any asset that did not come across.'},
    {"name": "scene.import.obs", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/import/obs"), "summary": "Read an OBS Studio scene collection and add its scenes to this one. Send the file's text as `content` (what a page's file picker reads) or a `path` on the mixer's machine. With `add_sources: true` the sources the scenes draw are added through source.add, and the answer says which were added and why any were not."},
    {"name": "scene.item.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/add"), "summary": "Put something on a scene's canvas. With no transform it lands in the next free cell, so a drop never needs a dialog."},
    {"name": "scene.item.align", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/align"), "summary": 'Line items up on an edge: left, right, top, bottom, center-x or center-y.'},
    {"name": "scene.item.arrange_grid", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/arrange_grid"), "summary": 'Lay items out in a grid of `cols` columns.'},
    {"name": "scene.item.bind", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/bind"), "summary": "Bind a geometry property to an expression over the collection's parameters, so changing a number moves everything that follows it."},
    {"name": "scene.item.copy", "scope": "operate", "mutating": True, "destructive": False, "rest": ("GET", "/api/v1/scenes/item/copy"), "summary": 'Copy an item into another scene. The copy keeps the transform and the filters and gets a new id.'},
    {"name": "scene.item.cover_canvas", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/cover_canvas"), "summary": 'Put items over the whole canvas, filling it and letting the overflow go.'},
    {"name": "scene.item.distribute", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/distribute"), "summary": 'Space items evenly between the two on the ends, horizontally or vertically.'},
    {"name": "scene.item.filter.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/filter/add"), "summary": 'Hang a filter on one item, so a camera keyed in one scene is not keyed in all of them.'},
    {"name": "scene.item.filter.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/scenes/item/filter/remove"), "summary": 'Take a filter off an item.'},
    {"name": "scene.item.filter.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/filter/set"), "summary": "Change one of an item's filters, or turn it off without taking it out."},
    {"name": "scene.item.fit_to_canvas", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/fit_to_canvas"), "summary": 'Put items over the whole canvas, keeping their aspect ratio inside it.'},
    {"name": "scene.item.group", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/group"), "summary": 'Put items into a group. The picture does not change.'},
    {"name": "scene.item.match_size", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/match_size"), "summary": 'Make items the same size as another one.'},
    {"name": "scene.item.move", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/move"), "summary": 'Move an item to another scene, keeping its transform and filters.'},
    {"name": "scene.item.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/scenes/item/remove"), "summary": 'Take an item off a scene.'},
    {"name": "scene.item.reorder", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/reorder"), "summary": 'Move an item up or down the stack, between two named neighbours.'},
    {"name": "scene.item.schema", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/item/schema"), "summary": "What one item type takes: a graphic's OGraf schema, or a source or filter plugin's settings schema. The same JSON Schema every client renders an inspector from."},
    {"name": "scene.item.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/set"), "summary": "Assign an item's properties. Only the keys named move; the rest are left alone, so calling it twice with the same body changes nothing the second time."},
    {"name": "scene.item.ungroup", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/item/ungroup"), "summary": 'Take a group apart, leaving every child exactly where it looked.'},
    {"name": "scene.layout.copy", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/layout/copy"), "summary": "Read one scene's geometry, to paste onto another."},
    {"name": "scene.layout.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/layout/list"), "summary": 'The layouts that ship with the core, with the parameters each one takes.'},
    {"name": "scene.layout.paste", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/layout/paste"), "summary": "Put one scene's geometry onto another's items, matched by name first and slot order second. Items that match nothing are left alone."},
    {"name": "scene.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes"), "summary": 'Every scene in the collection, with how many items it has, the sources it draws and whether it is armed.'},
    {"name": "scene.params.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/params/get"), "summary": "The collection's typed parameters, readable without their values, so a client discovers what is fillable before filling it."},
    {"name": "scene.params.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/params/set"), "summary": "Set the collection's parameter values, declaring any that are new. A `{{name}}` in any string property of any item follows them, so one call changes every lower third that uses it."},
    {"name": "scene.preview.frame", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/preview/frame"), "summary": 'A still of the armed scene as base64 JPEG, the floor every client has.'},
    {"name": "scene.preview.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/preview/set"), "summary": 'Arm a scene. The armed scene is the preview, and program.take with no argument takes it. after_take sets what is armed after a take, for every client.'},
    {"name": "scene.redo", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/redo"), "summary": 'Put back what your undo took away.'},
    {"name": "scene.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/scenes/{id}"), "summary": 'Delete a scene. What is on air is not touched.'},
    {"name": "scene.rename", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/{id}/rename"), "summary": "Change a scene's name, its colour, or both. Names and colours live on the document, so every client, the tally and an agent see the same ones."},
    {"name": "scene.transaction.abort", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/transaction/abort"), "summary": 'Throw your batch away. What you changed in it goes back to where it was, except where somebody else has changed it since.'},
    {"name": "scene.transaction.begin", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/transaction/begin"), "summary": "Start a batch. Everything you do until the commit applies on one frame or not at all, and undoes in one step. Other clients' edits go on meanwhile."},
    {"name": "scene.transaction.commit", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/transaction/commit"), "summary": 'Apply the batch.'},
    {"name": "scene.undo", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/scenes/undo"), "summary": "Undo your last change. Each client has its own stack, so this never takes back somebody else's. A drag marked with scene.history.mark undoes as one step."},
    {"name": "scene.validate", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/scenes/validate"), "summary": 'Overlaps, items off the canvas, safe area breaches and missing sources: what to fix before saying a scene is done.'},
    {"name": "setup.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/setup"), "summary": 'Where one piece stands, without starting anything.'},
    {"name": "setup.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/setup/list"), "summary": 'Where each piece the mixer sets up on first use stands: the browser renderer (`web`) and every first party plugin this copy carries.'},
    {"name": "setup.start", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/setup/start"), "summary": 'Set a piece up now, or join the set up already running, and answer at once with where it stands. Progress follows as `event/setup.changed`. Sources waiting on the piece start by themselves when it is ready.'},
    {"name": "sfx.import", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sfx/import"), "summary": 'Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file.'},
    {"name": "sfx.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/sfx/list"), "summary": 'Every sound pad, with its label, gain, bus and key, and the plays sounding now.'},
    {"name": "sfx.play", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sfx/play"), "summary": 'Fire a pad once into the programme mix, or its bus. Several can sound at once.'},
    {"name": "sfx.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/sfx/remove"), "summary": 'Delete a pad and its file, stopping any play of it first.'},
    {"name": "sfx.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sfx/set"), "summary": "Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it."},
    {"name": "sfx.stop", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sfx/stop"), "summary": 'Stop one play by id, every play of a pad by name, or with neither every pad sounding.'},
    {"name": "show.add", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows"), "summary": 'Make another show and start it: empty, a copy of a show (without its outputs, so nothing goes out twice), or from a project file.'},
    {"name": "show.add_many", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/add_many"), "summary": 'Make many shows in one call, such as every channel of a headend. The whole batch is checked first. With dry_run (the default) nothing is made: the answer says what would be, what its renditions would cost and whether the governor would admit them. Without it, every show that fits is made and the rest are refused with why; a show is made whole or not at all.'},
    {"name": "show.close", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/{id}/close"), "summary": "Close a show from the page's tab row, as quitting closes the app: nothing of it is deleted. It stops, and stays stopped across a restart of the station, unless keep_running, when it carries on in the background. Refused for the last open show. show.open brings it back."},
    {"name": "show.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/shows"), "summary": 'Every show on this machine: its name, whether it is running, what is on air, what its outputs send and what its process costs. `current` is the show a client reaches when it names none.'},
    {"name": "show.open", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/{id}/open"), "summary": 'Put a closed show back in the tab row. One that closing stopped starts again.'},
    {"name": "show.output.add", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/{id}/output/add"), "summary": "Send a show without compositing to another place: an address (SRT, RTMP, UDP, RTP or RIST), a platform and its key, or hls://<name> to serve it as HLS from this port. Left without a rendition it copies the input's bytes; with one it is planned and admitted by the governor. The key is write only."},
    {"name": "show.output.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/shows/{id}/output/remove"), "summary": 'Stop one output of a show without compositing and forget it, key and all.'},
    {"name": "show.output.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/{id}/output"), "summary": 'Change one output of a show without compositing, naming only what moves: another address, a new key, on or off, copy or a rendition.'},
    {"name": "show.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/shows/{id}"), "summary": 'Stop a show and remove it with its folder. Refused for the last show and for main, the show the station was started with.'},
    {"name": "show.remove_many", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/shows/remove_many"), "summary": 'Stop and remove many shows. Each id that cannot go (main, or one not there) is refused with why, and the rest go.'},
    {"name": "show.rename", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/{id}/rename"), "summary": 'Give a show another name. Its id stays.'},
    {"name": "show.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/{id}/set"), "summary": "Change a show's name, its input, or whether it composites. Turning compositing on starts a show process whose one source is the input and moves the outputs to it; turning it off hands them back to the direct host, when the show has one source and no scenes in use. A switch can take half a minute, so it answers at once with a task_id and the show as it is; task.get with that id carries this answer, with how long the outputs were off, once it is done."},
    {"name": "show.start", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/{id}/start"), "summary": 'Start a stopped or failed show.'},
    {"name": "show.stats", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/shows/stats"), "summary": "Health, input numbers and each output's numbers for many shows in one read, from what the station already holds, so it is cheap to call every second for two hundred shows. `fields` narrows it to health, input or outputs."},
    {"name": "show.stop", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/shows/{id}/stop"), "summary": 'Stop a show. It keeps its config, and stays stopped when the station starts again, until show.start.'},
    {"name": "snapshot.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/snapshot/{id}"), "summary": 'One JPEG: the whole contact sheet, the programme, or one source cut out of the mosaic.'},
    {"name": "source.add", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources"), "summary": 'Add a source while the mixer runs. Answers with the id it got and the whole source record.'},
    {"name": "source.audio.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/audio"), "summary": "Move a source's audio: the fader, the mute, and for a superimposed page the balance between its own sound and the videos under it."},
    {"name": "source.backup.return", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/backup/return"), "summary": "Go back from the backup to the source now, over the rule's transition. Refused while the source has no picture."},
    {"name": "source.backup.stay", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/backup/stay"), "summary": 'Keep the backup on even once the source is back, until source.backup.return.'},
    {"name": "source.duplicate", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/duplicate"), "summary": 'Add another source like one the mixer has: the same address and settings under a new id. A client cannot do this with source.add, because the address it is shown has everything after the host cut off.'},
    {"name": "source.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/sources/{id}"), "summary": 'One source. Refused with the ids that exist when there is no such source.'},
    {"name": "source.group", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/group"), "summary": 'Put sources in a tray folder. A tag for finding things, not a group on the canvas.'},
    {"name": "source.key_color", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/key_color"), "summary": 'The colour to key a source on: the colour at a point of its picture, or with no point the green or blue screen it stands in front of.'},
    {"name": "source.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/sources"), "summary": 'Every source, with its state, whether it has video and audio, and its fader.'},
    {"name": "source.missing", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/missing"), "summary": 'Sources that are not running, and why: failed, could not be started (with the error and the action that fixes it), removed, or unknown. Pass the ids a scene draws, or none for every one the mixer knows about.'},
    {"name": "source.on_loss.clear", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/on_loss/clear"), "summary": "Take a source's backup away. If the backup is on now, the source is drawn as itself again at once."},
    {"name": "source.on_loss.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/on_loss"), "summary": 'Give a source a backup: another source drawn in its place, wherever it appears, once it has had no picture for after_secs, and taken off again when it is back. Only the fields named change; a source with no backup yet needs `backup`.'},
    {"name": "source.page.input", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/page/input"), "summary": 'Click, scroll and type into a web page source, as a person would in a browser. Points are shares of the page from 0.0 to 1.0. Nothing waits on the page: events the renderer cannot keep up with are dropped and counted.'},
    {"name": "source.page.navigate", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/page/navigate"), "summary": "Take a web page source to another address, or back, forward or reload. A new address is kept as the source's own, so a saved project opens it there."},
    {"name": "source.remove", "scope": "operate", "mutating": True, "destructive": True, "rest": ("DELETE", "/api/v1/sources/{id}"), "summary": 'Remove a source. If it is on programme the mixer cuts to the slate first.'},
    {"name": "source.restart", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/restart"), "summary": "Build a source's pipeline again now, rather than waiting for its next retry. For a source that could not be started or was removed, use source.restore."},
    {"name": "source.restore", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/restore"), "summary": 'Put back a source that source.remove took away, as it was: same id, address, settings, fader and mute. The mixer remembers the last sixteen it removed, until it restarts.'},
    {"name": "source.seek", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/seek"), "summary": 'Move a seekable source to a position. Answers with where it actually landed.'},
    {"name": "source.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/sources/{id}/set"), "summary": 'Change a running source: its name and colour, its params, or where it runs. The name and colour live on the scene document. Moving a source between the core, a sidecar and a node is `place`; the programme keeps its frame rate across the move and the compositor covers the swap.'},
    {"name": "task.cancel", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/tasks/{id}/cancel"), "summary": 'Ask a piece of long running work to stop. Cooperative: the answer says the request landed, not that the work has stopped yet.'},
    {"name": "task.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/tasks/{id}"), "summary": 'How a piece of long running work is getting on, and its answer once it has one.'},
    {"name": "task.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/tasks"), "summary": 'Every background job this core knows about, newest first.'},
    {"name": "template.check", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/template/check"), "summary": 'Read an SVG or HTML template the way saving or drawing it would, and say what to fix. Writes nothing.'},
    {"name": "template.fields", "scope": "read", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/template/fields"), "summary": "A running graphic's fields: each one's label, type, default and what it shows now."},
    {"name": "template.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/template"), "summary": 'One template, with its SVG or HTML as written.'},
    {"name": "template.list", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/template/list"), "summary": 'The graphic templates: the built in packs and the SVG and HTML templates in the media library, each with its fields.'},
    {"name": "template.save", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/template/save"), "summary": 'Check an SVG or HTML template and write it into the media library.'},
    {"name": "token.create", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/token/create"), "summary": 'Make a token for one phone or tablet, with the read, operate (the default) or admin scope. The secret is in this answer and nowhere else: the mixer keeps only a digest of it. Open the page at https://<host>:<port>/#token=<token> to sign the device in.'},
    {"name": "token.list", "scope": "admin", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/token/list"), "summary": 'Every device token: its id, label, scope and when it was made. Never a secret.'},
    {"name": "token.revoke", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/token/revoke"), "summary": "Take a device token back. The device's next call is refused, including on a connection it already has open."},
    {"name": "tool.call", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/tool/call"), "summary": "Call one of a plugin's tools, in MCP's shape. The name is `<plugin>/<tool>`, or the bare tool name when only one plugin has it."},
    {"name": "ui.style.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/ui/style/get"), "summary": "The operator's own stylesheet for the web UI, applied after the theme on every page of this install. Empty when there is none."},
    {"name": "ui.style.set", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/ui/style/set"), "summary": "Keep a stylesheet for the web UI, applied after the chosen theme on every page of this install: override the theme's custom properties (--accent, --bg and the rest) or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was."},
    {"name": "user.add", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/user/add"), "summary": 'Make an account with a username, a role (view, operate or admin) and a password of at least 8 characters. The first account must be an admin, and once one exists the page asks everybody for a username and password instead of a token.'},
    {"name": "user.list", "scope": "admin", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/user/list"), "summary": 'Every account: its name, role, whether it is disabled, and how many sessions it has signed in. Never a password.'},
    {"name": "user.remove", "scope": "admin", "mutating": True, "destructive": True, "rest": ("POST", "/api/v1/user/remove"), "summary": 'Remove an account and end every session it has at once. The last admin cannot be removed while other accounts remain.'},
    {"name": "user.reset_password", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/user/reset_password"), "summary": 'Give an account a new password, for somebody who forgot theirs. Every session it has ends, so whoever knew the old password is signed out.'},
    {"name": "user.sessions", "scope": "admin", "mutating": False, "destructive": False, "rest": ("POST", "/api/v1/user/sessions"), "summary": "The signed in browsers, everybody's or one account's: when each signed in, from which address and browser, when it expires and when it was last seen."},
    {"name": "user.sign_out", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/user/sign_out"), "summary": 'End sessions: one by its id, every session of one account by its name, or with neither every session of everybody. Each browser it ends is asked to sign in again on its next call.'},
    {"name": "user.update", "scope": "admin", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/user/update"), "summary": "Change an account's role, confirm policy, or whether it is disabled. Disabling ends every session it has at once. The last admin cannot be disabled or given a lower role."},
    {"name": "vitals.get", "scope": "read", "mutating": False, "destructive": False, "rest": ("GET", "/api/v1/vitals"), "summary": "This show's health (its state and alarms, null in the first second) and the thresholds they are judged by."},
    {"name": "vitals.set", "scope": "operate", "mutating": True, "destructive": False, "rest": ("POST", "/api/v1/vitals/set"), "summary": 'Change the alarm thresholds, or whether a mosaic is kept up for the black and freeze checks while nobody is looking. Fields left out keep their defaults; a duration of 0 switches that check off. Applies within a second.'},
)

EVENT_NAMES = (
    "snapshot",
    "program.took",
    "scene.patch",
    "preview.changed",
    "source.state",
    "source.ended",
    "source.backup.on",
    "source.backup.off",
    "source.position",
    "output.state",
    "adbreak.changed",
    "ui.changed",
    "hook.blocked",
    "media.changed",
    "channel.changed",
    "channel.removed",
    "channel.refused",
    "meters",
    "tally",
    "alert",
    "telemetry",
    "agent.state",
    "multiview.layout",
    "multiview.frame",
    "preview.frame",
    "programme.frame",
    "setup.changed",
    "resync",
    "flush",
    "rendition.plan",
    "governor.shed",
    "show.changed",
    "show.removed",
    "show.health",
    "feed.failed",
    "feed.recovered",
    "presence.changed",
    "prompter.changed",
    "prompter.script.changed",
    "guest.changed",
    "fx.assigned",
    "health",
)

EXT_KEYS = {
    "multiview": {"value": '{fps: 1..30, width: 320..1920} or false', "implemented": True},
    "meters": {"value": 'true', "implemented": True},
    "tally": {"value": 'true', "implemented": True},
    "positions": {"value": 'true', "implemented": True},
    "thumb": {"value": '{fps}', "implemented": False},
    "preview": {"value": '{fps, width} or "full"', "implemented": True},
    "programme": {"value": '{fps, width} or true', "implemented": True},
    "telemetry": {"value": '{hz: 1..10}', "implemented": False},
    "agent": {"value": 'true or thresholds', "implemented": False},
}

class GeneratedMethods:
    """One coroutine per protocol method, over whatever transport the subclass has.

    `Client` inherits this and provides `_call`. Nothing here knows how the
    call travels, so the same generated file serves the WebSocket client and
    anything else that can answer a JSON-RPC request.
    """

    async def _call(self, method: str, params: Dict[str, Any]) -> Any:
        raise NotImplementedError(
            "this object has no transport: build it with godwinmix.connect()"
        )

    async def account_change_password(
        self,
        current: str,
        password: str,
    ) -> SignedOut:
        """Change the signed in person's own password, given the current one. Every other session of theirs ends; this one stays signed in. A token has no password and is refused."""
        params: Dict[str, Any] = {}
        params["current"] = current
        params["password"] = password
        return await self._call("account.change_password", params)

    async def account_get(
        self,
    ) -> AccountInfo:
        """Who this call is signed in as: the account and its role for a sign in, or that it is a token. Also whether this mixer has accounts at all."""
        params: Dict[str, Any] = {}
        return await self._call("account.get", params)

    async def adbreak_end(
        self,
    ) -> Dict[str, Any]:
        """Cut a running ad short, or disarm one that is scheduled."""
        params: Dict[str, Any] = {}
        return await self._call("adbreak.end", params)

    async def adbreak_start(
        self,
        uri: str,
        *,
        at_running_time_ms: Optional[int] = None,
        return_to: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Interrupt the programme with a clip, then rejoin live when it ends."""
        params: Dict[str, Any] = {}
        params["uri"] = uri
        if at_running_time_ms is not None:
            params["at_running_time_ms"] = at_running_time_ms
        if return_to is not None:
            params["return_to"] = return_to
        return await self._call("adbreak.start", params)

    async def agent_setup(
        self,
        tool: AgentTool,
        *,
        dir: Optional[str] = None,
        dry_run: Optional[bool] = None,
        env: Optional[Dict[str, Any]] = None,
        scope: Optional[SetupScope] = None,
    ) -> Setup:
        """Set an AI agent tool up to use this mixer: its MCP config gets one entry, godwinmix, that runs this mixer's own executable, and its skills folder gets the GodwinMix skills. Other entries are kept and a changed file is copied aside first. dry_run answers every file it would write. The answer says how to start the tool and a first thing to ask it."""
        params: Dict[str, Any] = {}
        params["tool"] = tool
        if dir is not None:
            params["dir"] = dir
        if dry_run is not None:
            params["dry_run"] = dry_run
        if env is not None:
            params["env"] = env
        if scope is not None:
            params["scope"] = scope
        return await self._call("agent.setup", params)

    async def agent_state(
        self,
        *,
        response_format: Optional[ResponseFormat] = None,
    ) -> Dict[str, Any]:
        """The compact document written for agents: the programme, each source's state and a motion score saying how much its picture is changing."""
        params: Dict[str, Any] = {}
        if response_format is not None:
            params["response_format"] = response_format
        return await self._call("agent.state", params)

    async def agent_tools(
        self,
    ) -> List[Detected]:
        """The AI agent tools this mixer can set up, the ones installed on its machine first, each with what was found: a command on PATH or a config folder."""
        params: Dict[str, Any] = {}
        return await self._call("agent.tools", params)

    async def audio_bus_add(
        self,
        id: str,
        *,
        cue: Optional[bool] = None,
        device: Optional[str] = None,
        gain: Optional[float] = None,
        minus: Optional[str] = None,
        muted: Optional[bool] = None,
        name: Optional[str] = None,
        sends: Optional[Dict[str, Any]] = None,
    ) -> BusStatus:
        """Add a bus beside the programme mix, live. Nothing is built for buses until the first one."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if cue is not None:
            params["cue"] = cue
        if device is not None:
            params["device"] = device
        if gain is not None:
            params["gain"] = gain
        if minus is not None:
            params["minus"] = minus
        if muted is not None:
            params["muted"] = muted
        if name is not None:
            params["name"] = name
        if sends is not None:
            params["sends"] = sends
        return await self._call("audio.bus.add", params)

    async def audio_bus_list(
        self,
    ) -> AudioStatus:
        """The programme master, every bus with its sends, and the sources marked cue."""
        params: Dict[str, Any] = {}
        return await self._call("audio.bus.list", params)

    async def audio_bus_remove(
        self,
        id: str,
    ) -> BusIdRequest:
        """Take a bus out, live. Refused while an output takes its sound from it."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("audio.bus.remove", params)

    async def audio_bus_set(
        self,
        id: str,
        *,
        device: Optional[str] = None,
        gain: Optional[float] = None,
        minus: Optional[str] = None,
        muted: Optional[bool] = None,
        name: Optional[str] = None,
    ) -> BusStatus:
        """Change a bus in place: its name, master, mute, the source a mix minus leaves out, or its sound card."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if device is not None:
            params["device"] = device
        if gain is not None:
            params["gain"] = gain
        if minus is not None:
            params["minus"] = minus
        if muted is not None:
            params["muted"] = muted
        if name is not None:
            params["name"] = name
        return await self._call("audio.bus.set", params)

    async def audio_cue_set(
        self,
        cue: bool,
        source: str,
        *,
        solo: Optional[bool] = None,
    ) -> AudioStatus:
        """Mark or clear a source for the cue bus. `solo` clears every other mark first."""
        params: Dict[str, Any] = {}
        params["cue"] = cue
        params["source"] = source
        if solo is not None:
            params["solo"] = solo
        return await self._call("audio.cue.set", params)

    async def audio_device_list(
        self,
    ) -> AudioDeviceList:
        """The sound outputs on the mixer's machine that a bus can play on."""
        params: Dict[str, Any] = {}
        return await self._call("audio.device.list", params)

    async def audio_master_set(
        self,
        *,
        gain: Optional[float] = None,
        muted: Optional[bool] = None,
    ) -> MasterConfig:
        """Move the programme's master fader or mute. Only what is named moves."""
        params: Dict[str, Any] = {}
        if gain is not None:
            params["gain"] = gain
        if muted is not None:
            params["muted"] = muted
        return await self._call("audio.master.set", params)

    async def audio_send_set(
        self,
        bus: str,
        level: float,
        source: str,
    ) -> BusStatus:
        """Set how much of one source goes to one bus. 0 takes it off the bus."""
        params: Dict[str, Any] = {}
        params["bus"] = bus
        params["level"] = level
        params["source"] = source
        return await self._call("audio.send.set", params)

    async def channel_add(
        self,
        name: str,
        *,
        app: Optional[str] = None,
        auto_source: Optional[bool] = None,
        feed: Optional[Union[FeedRequest, None]] = None,
        key_mode: Optional[Union[KeyMode, None]] = None,
        protocols: Optional[List[ChannelProtocol]] = None,
        secret: Optional[str] = None,
    ) -> ChannelAdded:
        """Make a channel and its first key, which is in this answer. channel.key.reveal reads it again later. `feed` says what gives it its picture: {"kind": "programme"} for this mixer's programme, {"kind": "pull", "url": ...} for a stream it pulls, or an encoder publishing to it when left out."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if app is not None:
            params["app"] = app
        if auto_source is not None:
            params["auto_source"] = auto_source
        if feed is not None:
            params["feed"] = feed
        if key_mode is not None:
            params["key_mode"] = key_mode
        if protocols is not None:
            params["protocols"] = protocols
        if secret is not None:
            params["secret"] = secret
        return await self._call("channel.add", params)

    async def channel_certificate_generate(
        self,
        *,
        names: Optional[List[str]] = None,
    ) -> CertificateInfo:
        """Make a self signed certificate for RTMPS, for this machine's addresses unless names are given. Encoders must be told to accept it; one from a certificate authority needs no such step."""
        params: Dict[str, Any] = {}
        if names is not None:
            params["names"] = names
        return await self._call("channel.certificate.generate", params)

    async def channel_certificate_set(
        self,
        cert: str,
        key: str,
    ) -> CertificateInfo:
        """Give RTMPS a certificate: the PEM of the certificate (and its chain) and of its private key, as a certificate authority issued them. Checked before it is kept; the key is sealed and never read back."""
        params: Dict[str, Any] = {}
        params["cert"] = cert
        params["key"] = key
        return await self._call("channel.certificate.set", params)

    async def channel_destination_add(
        self,
        id: str,
        platform: str,
        *,
        enabled: Optional[bool] = None,
        key: Optional[str] = None,
        label: Optional[str] = None,
        rendition: Optional[Union[RenditionChoice, None]] = None,
        server: Optional[str] = None,
        stream: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Send a channel's stream on to YouTube, Facebook, Twitch, an RTMP server or an SRT receiver as it arrives. Nothing is decoded or encoded. The key is write only."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["platform"] = platform
        if enabled is not None:
            params["enabled"] = enabled
        if key is not None:
            params["key"] = key
        if label is not None:
            params["label"] = label
        if rendition is not None:
            params["rendition"] = rendition
        if server is not None:
            params["server"] = server
        if stream is not None:
            params["stream"] = stream
        return await self._call("channel.destination.add", params)

    async def channel_destination_remove(
        self,
        destination: str,
        id: str,
    ) -> Dict[str, Any]:
        """Stop sending a channel's stream to one destination and forget it. The publisher and the other destinations are not touched."""
        params: Dict[str, Any] = {}
        params["destination"] = destination
        params["id"] = id
        return await self._call("channel.destination.remove", params)

    async def channel_destination_set(
        self,
        destination: str,
        id: str,
        *,
        enabled: Optional[bool] = None,
        key: Optional[str] = None,
        label: Optional[str] = None,
        part_ms: Optional[int] = None,
        rendition: Optional[Union[RenditionChoice, None]] = None,
        server: Optional[str] = None,
        stream: Optional[str] = None,
        ways: Optional[List[str]] = None,
    ) -> Dict[str, Any]:
        """Change one of a channel's destinations, naming only what moves: a new key, another server, which stream it sends, on or off. A key left out is kept."""
        params: Dict[str, Any] = {}
        params["destination"] = destination
        params["id"] = id
        if enabled is not None:
            params["enabled"] = enabled
        if key is not None:
            params["key"] = key
        if label is not None:
            params["label"] = label
        if part_ms is not None:
            params["part_ms"] = part_ms
        if rendition is not None:
            params["rendition"] = rendition
        if server is not None:
            params["server"] = server
        if stream is not None:
            params["stream"] = stream
        if ways is not None:
            params["ways"] = ways
        return await self._call("channel.destination.set", params)

    async def channel_destination_to_output(
        self,
        destination: str,
        id: str,
        *,
        remove: Optional[bool] = None,
        show: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Send the programme where one of a channel's destinations points, with its key and format, as a new output. The key is read inside the core and never sent back. `remove` (on unless false) takes the destination off the channel."""
        params: Dict[str, Any] = {}
        params["destination"] = destination
        params["id"] = id
        if remove is not None:
            params["remove"] = remove
        if show is not None:
            params["show"] = show
        return await self._call("channel.destination.to_output", params)

    async def channel_get(
        self,
        id: str,
    ) -> Channel:
        """One channel."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("channel.get", params)

    async def channel_key_add(
        self,
        id: str,
        *,
        label: Optional[str] = None,
        secret: Optional[str] = None,
    ) -> KeyAdded:
        """Make another key for a channel, to give to one more person or encoder. The key is in this answer, and channel.key.reveal reads it again later."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if label is not None:
            params["label"] = label
        if secret is not None:
            params["secret"] = secret
        return await self._call("channel.key.add", params)

    async def channel_key_remove(
        self,
        id: str,
        key: str,
    ) -> Channel:
        """Take one key back. A publisher on air with it is cut off and the next one is turned away; the other keys are untouched."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["key"] = key
        return await self._call("channel.key.remove", params)

    async def channel_key_reveal(
        self,
        id: str,
        key: str,
    ) -> KeyRevealed:
        """Read one key of a channel back, to give it to an encoder again. Admin only; a list shows only the last four characters. Each read is logged with who asked, never with the key."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["key"] = key
        return await self._call("channel.key.reveal", params)

    async def channel_link_add(
        self,
        id: str,
        label: str,
        url: str,
        *,
        place: Optional[Union[LinkPlace, None]] = None,
        shown: Optional[bool] = None,
    ) -> ChannelLinks:
        """Add a link viewers can click on the channel's watch page: a label and an http or https address, shown at once unless `shown` is false, `below` the player or `over` it. Twelve at most on a channel."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["label"] = label
        params["url"] = url
        if place is not None:
            params["place"] = place
        if shown is not None:
            params["shown"] = shown
        return await self._call("channel.link.add", params)

    async def channel_link_list(
        self,
        id: str,
    ) -> ChannelLinks:
        """A channel's viewer links, shown or hidden, in the order a viewer sees them."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("channel.link.list", params)

    async def channel_link_remove(
        self,
        id: str,
        link: str,
    ) -> ChannelLinks:
        """Take a viewer link off a channel for good. To take it off the page for now, set `shown` false with channel.link.set instead."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["link"] = link
        return await self._call("channel.link.remove", params)

    async def channel_link_set(
        self,
        id: str,
        link: str,
        *,
        label: Optional[str] = None,
        place: Optional[Union[LinkPlace, None]] = None,
        shown: Optional[bool] = None,
        url: Optional[str] = None,
    ) -> ChannelLinks:
        """Change a viewer link's label, address or place, or show or hide it with `shown`. Viewers watching now see the change within a few seconds. Only what is named moves."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["link"] = link
        if label is not None:
            params["label"] = label
        if place is not None:
            params["place"] = place
        if shown is not None:
            params["shown"] = shown
        if url is not None:
            params["url"] = url
        return await self._call("channel.link.set", params)

    async def channel_list(
        self,
    ) -> ChannelList:
        """Every channel with its keys (as hints), what feeds it (this mixer's programme, an encoder, or an address it pulls) and how that is going, the address to publish to over each protocol it has on, and what is live on it; and which ingest ports are open and for which channels."""
        params: Dict[str, Any] = {}
        return await self._call("channel.list", params)

    async def channel_remove(
        self,
        id: str,
    ) -> ChannelRemoved:
        """Remove a channel and forget its keys. Sources it made that no scene holds go with it."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("channel.remove", params)

    async def channel_set(
        self,
        id: str,
        *,
        app: Optional[str] = None,
        auto_source: Optional[bool] = None,
        enabled: Optional[bool] = None,
        feed: Optional[Union[FeedRequest, None]] = None,
        key_mode: Optional[Union[KeyMode, None]] = None,
        name: Optional[str] = None,
        protocols: Optional[List[ChannelProtocol]] = None,
        rtmps: Optional[Union[Rtmps, None]] = None,
    ) -> Channel:
        """Rename a channel, switch it on or off, or change its application name, whether its streams become sources, how its key is given, which protocols it takes (rtmp, srt, whip) or RTMPS and its port, or what feeds it (`feed`: programme, encoder, or pull with a url that is never read back). A port opens when the first channel needs it and closes when the last one stops. Only what is named moves."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if app is not None:
            params["app"] = app
        if auto_source is not None:
            params["auto_source"] = auto_source
        if enabled is not None:
            params["enabled"] = enabled
        if feed is not None:
            params["feed"] = feed
        if key_mode is not None:
            params["key_mode"] = key_mode
        if name is not None:
            params["name"] = name
        if protocols is not None:
            params["protocols"] = protocols
        if rtmps is not None:
            params["rtmps"] = rtmps
        return await self._call("channel.set", params)

    async def channel_thumbnail(
        self,
        id: str,
        *,
        stream: Optional[str] = None,
        width: Optional[int] = None,
    ) -> Dict[str, Any]:
        """A live channel stream's picture as a small JPEG in base64, {channel, stream, jpeg, width, height, at_ms}, or {pending: true, retry_after_ms} while the first keyframe is on its way. Keyframes only, about one a second, for ten seconds after an ask; nothing is decoded between asks. GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg serves the JPEG itself."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if stream is not None:
            params["stream"] = stream
        if width is not None:
            params["width"] = width
        return await self._call("channel.thumbnail", params)

    async def codec_list(
        self,
    ) -> Dict[str, Any]:
        """Every codec and element in the catalogue, which of them this machine actually has, and what it would pick."""
        params: Dict[str, Any] = {}
        return await self._call("codec.list", params)

    async def config_get(
        self,
        *,
        keys: Optional[List[str]] = None,
    ) -> ConfigGetResult:
        """The mixer's settings: each key's value in the config file, its default, when a change to it takes effect, and which keys are waiting for a restart. Secrets say only whether one is set."""
        params: Dict[str, Any] = {}
        if keys is not None:
            params["keys"] = keys
        return await self._call("config.get", params)

    async def config_reset(
        self,
        keys: List[str],
        *,
        dry_run: Optional[bool] = None,
    ) -> ConfigSetResult:
        """Put settings back to their defaults by taking them out of the config file. Answers like config.set."""
        params: Dict[str, Any] = {}
        params["keys"] = keys
        if dry_run is not None:
            params["dry_run"] = dry_run
        return await self._call("config.reset", params)

    async def config_schema(
        self,
    ) -> Dict[str, Any]:
        """Every setting config.set takes, as one JSON Schema: type, title, description, default, range or choices, and x-gmx-applies (live, next_source or restart)."""
        params: Dict[str, Any] = {}
        return await self._call("config.schema", params)

    async def config_set(
        self,
        values: Dict[str, Any],
        *,
        dry_run: Optional[bool] = None,
    ) -> ConfigSetResult:
        """Change settings in the config file, keeping its comments. Every value is checked first and nothing is written unless all of them fit. Live keys take effect at once; the answer says which wait for the next source or a restart."""
        params: Dict[str, Any] = {}
        params["values"] = values
        if dry_run is not None:
            params["dry_run"] = dry_run
        return await self._call("config.set", params)

    async def core_api(
        self,
    ) -> Dict[str, Any]:
        """Every method, event and type as JSON Schema. The same document as protocol.json and `godwinmix --api-info`."""
        params: Dict[str, Any] = {}
        return await self._call("core.api", params)

    async def core_doctor(
        self,
    ) -> Dict[str, Any]:
        """The environment checks: GStreamer, the elements, the config, the disk and the ports. The same list `gmx doctor` prints."""
        params: Dict[str, Any] = {}
        return await self._call("core.doctor", params)

    async def core_info(
        self,
    ) -> CoreInfo:
        """What this core is, what it can do, and where its edges are."""
        params: Dict[str, Any] = {}
        return await self._call("core.info", params)

    async def core_restart(
        self,
    ) -> RestartAnswer:
        """Stop the mixer and have it started again, when something will start it again. On a supervised core (core.info restart.possible) it answers restarting: true and exits; the programme is off air until it is back. On a core started by hand it answers restarting: false, says how to restart it, and keeps running."""
        params: Dict[str, Any] = {}
        return await self._call("core.restart", params)

    async def core_session_log(
        self,
        *,
        secs: Optional[int] = None,
    ) -> Dict[str, Any]:
        """The append only record of everything that happened, back as far as you ask."""
        params: Dict[str, Any] = {}
        if secs is not None:
            params["secs"] = secs
        return await self._call("core.session_log", params)

    async def core_shutdown(
        self,
    ) -> Dict[str, Any]:
        """Stop the mixer, and with it the programme. Nothing else takes the show off air, so this is deliberately its own call."""
        params: Dict[str, Any] = {}
        return await self._call("core.shutdown", params)

    async def core_startup_report(
        self,
    ) -> Dict[str, Any]:
        """How long each stage of the start took, and what was over the 250 ms mark."""
        params: Dict[str, Any] = {}
        return await self._call("core.startup_report", params)

    async def core_status(
        self,
    ) -> MixerStatus:
        """The full state: programme, every source, every output, the multiview grid, the encoder backend and any ad break."""
        params: Dict[str, Any] = {}
        return await self._call("core.status", params)

    async def core_subscribe(
        self,
        *,
        events: Optional[List[str]] = None,
        ext: Optional[Ext] = None,
        show: Optional[str] = None,
    ) -> SubscribeResult:
        """Subscribe to the event stream. WebSocket only: the core answers event/snapshot then deltas, ending every batch with event/flush."""
        params: Dict[str, Any] = {}
        if events is not None:
            params["events"] = events
        if ext is not None:
            params["ext"] = ext
        if show is not None:
            params["show"] = show
        return await self._call("core.subscribe", params)

    async def device_discover(
        self,
        *,
        timeout_ms: Optional[int] = None,
    ) -> Dict[str, Any]:
        """Ask every device plugin what it can see: cameras, NDI senders, publishers. Each candidate's params are ready for source.add."""
        params: Dict[str, Any] = {}
        if timeout_ms is not None:
            params["timeout_ms"] = timeout_ms
        return await self._call("device.discover", params)

    async def feed_add(
        self,
        address: str,
        id: str,
        *,
        format: Optional[FeedFormat] = None,
        headers: Optional[Dict[str, Any]] = None,
        interval_s: Optional[float] = None,
        paused: Optional[bool] = None,
        timeout_s: Optional[float] = None,
    ) -> FeedStatus:
        """Add a live data feed: an http(s) address polled every `interval_s` (5 s at least, 30 by default, honouring ETag and Last-Modified), a ws(s) address whose messages are read as they come, or an http(s) event stream with format sse. Header values are sealed."""
        params: Dict[str, Any] = {}
        params["address"] = address
        params["id"] = id
        if format is not None:
            params["format"] = format
        if headers is not None:
            params["headers"] = headers
        if interval_s is not None:
            params["interval_s"] = interval_s
        if paused is not None:
            params["paused"] = paused
        if timeout_s is not None:
            params["timeout_s"] = timeout_s
        return await self._call("feed.add", params)

    async def feed_binding_add(
        self,
        feed: str,
        to: BindingTarget,
        *,
        id: Optional[str] = None,
        join: Optional[str] = None,
        limit: Optional[int] = None,
        paused: Optional[bool] = None,
        select: Optional[str] = None,
        template: Optional[str] = None,
    ) -> BindingStatus:
        """Bind a value in a feed to a target: a source's param by path (`params.text`, `params.items`, `params.fields.headline`), a graphic's field through its update action, or a scene parameter. It writes at once if the feed has been read, and after that only when the value changes."""
        params: Dict[str, Any] = {}
        params["feed"] = feed
        params["to"] = to
        if id is not None:
            params["id"] = id
        if join is not None:
            params["join"] = join
        if limit is not None:
            params["limit"] = limit
        if paused is not None:
            params["paused"] = paused
        if select is not None:
            params["select"] = select
        if template is not None:
            params["template"] = template
        return await self._call("feed.binding.add", params)

    async def feed_binding_pause(
        self,
        id: str,
        *,
        paused: Optional[bool] = None,
    ) -> BindingStatus:
        """Stop a binding writing, or start it again with paused false. Started again, it writes what the feed holds now."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if paused is not None:
            params["paused"] = paused
        return await self._call("feed.binding.pause", params)

    async def feed_binding_remove(
        self,
        id: str,
    ) -> Dict[str, Any]:
        """Forget a binding. What it wrote stays on air."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("feed.binding.remove", params)

    async def feed_binding_set(
        self,
        id: str,
        *,
        join: Optional[str] = None,
        limit: Optional[int] = None,
        select: Optional[str] = None,
        template: Optional[str] = None,
        to: Optional[Union[BindingTarget, None]] = None,
    ) -> BindingStatus:
        """Change a binding's selection or target. Only what is named changes, and the value is written again at once."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if join is not None:
            params["join"] = join
        if limit is not None:
            params["limit"] = limit
        if select is not None:
            params["select"] = select
        if template is not None:
            params["template"] = template
        if to is not None:
            params["to"] = to
        return await self._call("feed.binding.set", params)

    async def feed_list(
        self,
    ) -> FeedList:
        """Every live data feed with its state (ok, failing with the reason, paused), when it was last read and last changed, and every binding with the value it last wrote."""
        params: Dict[str, Any] = {}
        return await self._call("feed.list", params)

    async def feed_pause(
        self,
        id: str,
        *,
        paused: Optional[bool] = None,
    ) -> FeedStatus:
        """Stop reading a feed, or start it again with paused false. While paused nothing is fetched and nothing is written; what was written stays on air."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if paused is not None:
            params["paused"] = paused
        return await self._call("feed.pause", params)

    async def feed_refresh(
        self,
        id: str,
    ) -> FeedStatus:
        """Fetch a polled feed now rather than at the end of its interval. A pushed feed that is waiting to reconnect tries at once."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("feed.refresh", params)

    async def feed_remove(
        self,
        id: str,
    ) -> Dict[str, Any]:
        """Stop and forget a feed, its sealed headers and every binding that reads it. What they wrote stays on air until something else changes it."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("feed.remove", params)

    async def feed_set(
        self,
        id: str,
        *,
        address: Optional[str] = None,
        format: Optional[Union[FeedFormat, None]] = None,
        headers: Optional[Dict[str, Any]] = None,
        interval_s: Optional[float] = None,
        timeout_s: Optional[float] = None,
    ) -> FeedStatus:
        """Change a feed's address, format, interval, timeout or headers. Only what is named changes; a header value of "__secret__" keeps the stored one."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if address is not None:
            params["address"] = address
        if format is not None:
            params["format"] = format
        if headers is not None:
            params["headers"] = headers
        if interval_s is not None:
            params["interval_s"] = interval_s
        if timeout_s is not None:
            params["timeout_s"] = timeout_s
        return await self._call("feed.set", params)

    async def feed_test(
        self,
        *,
        address: Optional[str] = None,
        format: Optional[Union[FeedFormat, None]] = None,
        fresh: Optional[bool] = None,
        headers: Optional[Dict[str, Any]] = None,
        id: Optional[str] = None,
        join: Optional[str] = None,
        limit: Optional[int] = None,
        select: Optional[str] = None,
        template: Optional[str] = None,
        timeout_s: Optional[float] = None,
    ) -> FeedTestResult:
        """Fetch a feed once and show what came back: its top keys, a cut down copy, and every path with an example. With `select` (and `template`, `limit`, `join`) it also shows what that picks and what a binding would write. A path that picks nothing is refused with where it stopped and the keys there. Nothing is stored and nothing is written."""
        params: Dict[str, Any] = {}
        if address is not None:
            params["address"] = address
        if format is not None:
            params["format"] = format
        if fresh is not None:
            params["fresh"] = fresh
        if headers is not None:
            params["headers"] = headers
        if id is not None:
            params["id"] = id
        if join is not None:
            params["join"] = join
        if limit is not None:
            params["limit"] = limit
        if select is not None:
            params["select"] = select
        if template is not None:
            params["template"] = template
        if timeout_s is not None:
            params["timeout_s"] = timeout_s
        return await self._call("feed.test", params)

    async def filter_add(
        self,
        id: str,
        type: str,
        *,
        params: Optional[Dict[str, Any]] = None,
        programme: Optional[bool] = None,
        side: Optional[str] = None,
        source: Optional[str] = None,
    ) -> FilterRecord:
        """Hang a filter on one source or on the programme, live."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["type"] = type
        if params is not None:
            params["params"] = params
        if programme is not None:
            params["programme"] = programme
        if side is not None:
            params["side"] = side
        if source is not None:
            params["source"] = source
        return await self._call("filter.add", params)

    async def filter_cutout(
        self,
    ) -> CutoutReadiness:
        """Whether the cutouts are ready: how many are still opening their model, and so draw nothing of the camera, and how many cut the person out."""
        params: Dict[str, Any] = {}
        return await self._call("filter.cutout", params)

    async def filter_list(
        self,
    ) -> FilterListing:
        """Every filter in place, with what it is and where it sits."""
        params: Dict[str, Any] = {}
        return await self._call("filter.list", params)

    async def filter_remove(
        self,
        id: str,
    ) -> FilterRemoved:
        """Take a filter out of the pipeline."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("filter.remove", params)

    async def filter_set(
        self,
        id: str,
        *,
        params: Optional[Dict[str, Any]] = None,
    ) -> FilterRecord:
        """Change a filter's settings in place. A filter that cannot take the change while running says so rather than being restarted behind your back."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if params is not None:
            params["params"] = params
        return await self._call("filter.set", params)

    async def fx_assign(
        self,
        *,
        scene: Optional[str] = None,
        transition: Optional[str] = None,
    ) -> FxAssignments:
        """Choose the transition a take uses when it names none, for one scene or for every take."""
        params: Dict[str, Any] = {}
        if scene is not None:
            params["scene"] = scene
        if transition is not None:
            params["transition"] = transition
        return await self._call("fx.assign", params)

    async def fx_fire(
        self,
        name: str,
        *,
        blend: Optional[Union[FxBlend, None]] = None,
        opacity: Optional[float] = None,
    ) -> FxFired:
        """Play an effect over the programme once: drawn on top of whatever is on air until its clip ends."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if blend is not None:
            params["blend"] = blend
        if opacity is not None:
            params["opacity"] = opacity
        return await self._call("fx.fire", params)

    async def fx_import(
        self,
        path: str,
        *,
        blend: Optional[Union[FxBlend, None]] = None,
        cut_at_ms: Optional[int] = None,
        kind: Optional[Union[FxKind, None]] = None,
        name: Optional[str] = None,
        replace: Optional[bool] = None,
    ) -> FxImported:
        """Import a transition or effect from a file, a folder or a zip on the mixer's machine, measuring what it is and where it covers the picture."""
        params: Dict[str, Any] = {}
        params["path"] = path
        if blend is not None:
            params["blend"] = blend
        if cut_at_ms is not None:
            params["cut_at_ms"] = cut_at_ms
        if kind is not None:
            params["kind"] = kind
        if name is not None:
            params["name"] = name
        if replace is not None:
            params["replace"] = replace
        return await self._call("fx.import", params)

    async def fx_list(
        self,
        *,
        role: Optional[str] = None,
    ) -> FxList:
        """The imported transitions and effects, with what each is and whether it runs on the GPU here."""
        params: Dict[str, Any] = {}
        if role is not None:
            params["role"] = role
        return await self._call("fx.list", params)

    async def fx_preview(
        self,
        name: str,
    ) -> FxPreview:
        """A moving preview of an item: twelve frames side by side in one JPEG, made once and kept."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("fx.preview", params)

    async def fx_remove(
        self,
        name: str,
    ) -> Dict[str, Any]:
        """Delete an imported item from the library. The starter set cannot be deleted."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("fx.remove", params)

    async def fx_set(
        self,
        name: str,
        *,
        blend: Optional[Union[FxBlend, None]] = None,
        cut_at_ms: Optional[int] = None,
        duration_ms: Optional[int] = None,
        effect: Optional[bool] = None,
        invert: Optional[bool] = None,
        softness: Optional[float] = None,
        title: Optional[str] = None,
        transition: Optional[bool] = None,
    ) -> FxEntry:
        """Change an imported item: its blend, its cut point, its length, whether it is a transition or an effect."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if blend is not None:
            params["blend"] = blend
        if cut_at_ms is not None:
            params["cut_at_ms"] = cut_at_ms
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if effect is not None:
            params["effect"] = effect
        if invert is not None:
            params["invert"] = invert
        if softness is not None:
            params["softness"] = softness
        if title is not None:
            params["title"] = title
        if transition is not None:
            params["transition"] = transition
        return await self._call("fx.set", params)

    async def gallery_duplicate(
        self,
        *,
        id: Optional[str] = None,
        name: Optional[str] = None,
    ) -> GallerySaved:
        """Copy an item, shipped ones included, under a new name."""
        params: Dict[str, Any] = {}
        if id is not None:
            params["id"] = id
        if name is not None:
            params["name"] = name
        return await self._call("gallery.duplicate", params)

    async def gallery_edit(
        self,
        *,
        description: Optional[str] = None,
        id: Optional[str] = None,
        name: Optional[str] = None,
        tags: Any = None,
        values: Optional[Dict[str, Any]] = None,
        zone: Optional[str] = None,
    ) -> GallerySaved:
        """Change an item's name, tags, description, zone or the values it fills its fields with."""
        params: Dict[str, Any] = {}
        if description is not None:
            params["description"] = description
        if id is not None:
            params["id"] = id
        if name is not None:
            params["name"] = name
        if tags is not None:
            params["tags"] = tags
        if values is not None:
            params["values"] = values
        if zone is not None:
            params["zone"] = zone
        return await self._call("gallery.edit", params)

    async def gallery_export(
        self,
        *,
        ids: Any = None,
        path: Optional[str] = None,
    ) -> GalleryExported:
        """Write gallery items to one zip on the mixer, to carry a look to another mixer."""
        params: Dict[str, Any] = {}
        if ids is not None:
            params["ids"] = ids
        if path is not None:
            params["path"] = path
        return await self._call("gallery.export", params)

    async def gallery_import(
        self,
        *,
        data: Optional[str] = None,
        filename: Optional[str] = None,
        path: Optional[str] = None,
        replace: Optional[bool] = None,
    ) -> GalleryImported:
        """Take files into the gallery: a gallery zip, an SVG, an HTML page or folder, an OGraf package, a picture or a clip. Each is checked; refused ones say why and how to fix them."""
        params: Dict[str, Any] = {}
        if data is not None:
            params["data"] = data
        if filename is not None:
            params["filename"] = filename
        if path is not None:
            params["path"] = path
        if replace is not None:
            params["replace"] = replace
        return await self._call("gallery.import", params)

    async def gallery_list(
        self,
        *,
        kind: Optional[str] = None,
        limit: Optional[int] = None,
        query: Optional[str] = None,
    ) -> GalleryList:
        """The Graphics gallery: every lower third, background, ticker, bug, title card, page, clip and virtual set, made here or shipped, with what each is and where it goes."""
        params: Dict[str, Any] = {}
        if kind is not None:
            params["kind"] = kind
        if limit is not None:
            params["limit"] = limit
        if query is not None:
            params["query"] = query
        return await self._call("gallery.list", params)

    async def gallery_place(
        self,
        *,
        camera: Optional[str] = None,
        id: Optional[str] = None,
        scene: Optional[str] = None,
        screen: Optional[str] = None,
        values: Optional[Dict[str, Any]] = None,
        visible: Optional[bool] = None,
        zone: Optional[str] = None,
    ) -> GalleryPlaced:
        """Add a gallery item to a scene in its zone (a lower third low on the left, a background under everything, a bug in the corner), hidden until gallery.show. A set becomes a new scene."""
        params: Dict[str, Any] = {}
        if camera is not None:
            params["camera"] = camera
        if id is not None:
            params["id"] = id
        if scene is not None:
            params["scene"] = scene
        if screen is not None:
            params["screen"] = screen
        if values is not None:
            params["values"] = values
        if visible is not None:
            params["visible"] = visible
        if zone is not None:
            params["zone"] = zone
        return await self._call("gallery.place", params)

    async def gallery_preview(
        self,
        *,
        background: Optional[str] = None,
        id: Optional[str] = None,
        values: Optional[Dict[str, Any]] = None,
        width: Optional[int] = None,
    ) -> GalleryPreview:
        """A picture of a gallery item as it would land on the canvas, transparent parts over a checkerboard, drawn on demand."""
        params: Dict[str, Any] = {}
        if background is not None:
            params["background"] = background
        if id is not None:
            params["id"] = id
        if values is not None:
            params["values"] = values
        if width is not None:
            params["width"] = width
        return await self._call("gallery.preview", params)

    async def gallery_remove(
        self,
        *,
        id: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Delete a saved item and its files. Refused while a source shows it."""
        params: Dict[str, Any] = {}
        if id is not None:
            params["id"] = id
        return await self._call("gallery.remove", params)

    async def gallery_save(
        self,
        *,
        data: Optional[str] = None,
        description: Optional[str] = None,
        file: Optional[str] = None,
        filename: Optional[str] = None,
        files: Optional[Dict[str, Any]] = None,
        html: Optional[str] = None,
        kind: Optional[str] = None,
        made_by: Optional[str] = None,
        moves: Optional[bool] = None,
        name: Optional[str] = None,
        replace: Optional[bool] = None,
        set: Optional[Union[SetSpec, None]] = None,
        source: Any = None,
        svg: Optional[str] = None,
        tags: Any = None,
        transparent: Optional[bool] = None,
        values: Optional[Dict[str, Any]] = None,
        zone: Optional[str] = None,
    ) -> GallerySaved:
        """Save a graphic of any kind into the gallery with a name, tags and a description: an SVG template, an HTML page, a picture or clip, a ticker or text, or a virtual set."""
        params: Dict[str, Any] = {}
        if data is not None:
            params["data"] = data
        if description is not None:
            params["description"] = description
        if file is not None:
            params["file"] = file
        if filename is not None:
            params["filename"] = filename
        if files is not None:
            params["files"] = files
        if html is not None:
            params["html"] = html
        if kind is not None:
            params["kind"] = kind
        if made_by is not None:
            params["made_by"] = made_by
        if moves is not None:
            params["moves"] = moves
        if name is not None:
            params["name"] = name
        if replace is not None:
            params["replace"] = replace
        if set is not None:
            params["set"] = set
        if source is not None:
            params["source"] = source
        if svg is not None:
            params["svg"] = svg
        if tags is not None:
            params["tags"] = tags
        if transparent is not None:
            params["transparent"] = transparent
        if values is not None:
            params["values"] = values
        if zone is not None:
            params["zone"] = zone
        return await self._call("gallery.save", params)

    async def gallery_show(
        self,
        *,
        id: Optional[str] = None,
        scene: Optional[str] = None,
        visible: Optional[bool] = None,
    ) -> GalleryShown:
        """Show a placed gallery item on air, or hide it, taking its scene when that scene is not on air. For a set, take its scene."""
        params: Dict[str, Any] = {}
        if id is not None:
            params["id"] = id
        if scene is not None:
            params["scene"] = scene
        if visible is not None:
            params["visible"] = visible
        return await self._call("gallery.show", params)

    async def governor_calibrate(
        self,
        *,
        confirm: Optional[bool] = None,
    ) -> CalibrateResult:
        """Measure this machine's encoders again, in the background, a few seconds of every core. Refused while anything is on air unless `confirm` is true."""
        params: Dict[str, Any] = {}
        if confirm is not None:
            params["confirm"] = confirm
        return await self._call("governor.calibrate", params)

    async def governor_status(
        self,
    ) -> GovernorStatus:
        """The resource governor: when this machine was measured, what is in use and free on the CPU and each GPU encoder, and what was shed to keep the programme whole."""
        params: Dict[str, Any] = {}
        return await self._call("governor.status", params)

    async def gpu_rebalance(
        self,
        *,
        dry_run: Optional[bool] = None,
        only: Optional[List[str]] = None,
    ) -> GpuRebalance:
        """Even the NVIDIA cards out: move the fewest channels placed by gpu auto from the busiest card to the idlest, by the work the governor holds on each. A channel placed by auto stays on its card while it runs, so this is the only thing that moves one, and each move restarts its encode. only limits it to some shows or channels; dry_run answers the moves and makes none. A station answers it."""
        params: Dict[str, Any] = {}
        if dry_run is not None:
            params["dry_run"] = dry_run
        if only is not None:
            params["only"] = only
        return await self._call("gpu.rebalance", params)

    async def gpu_status(
        self,
        *,
        since_ms: Optional[int] = None,
    ) -> GpuStatus:
        """Every NVIDIA GPU on this machine: encoder, decoder and 3D use, video memory, encoder sessions, temperature, power and clocks, now and over the last two minutes, and from a station the shows and channels converting on each. Read once a second from NVML or nvidia-smi while a client keeps asking, and not at all otherwise. No GPUs, and a note, on a machine without one."""
        params: Dict[str, Any] = {}
        if since_ms is not None:
            params["since_ms"] = since_ms
        return await self._call("gpu.status", params)

    async def guest_invite_create(
        self,
        name: str,
        *,
        base: Optional[str] = None,
        expires_in_secs: Optional[int] = None,
        id: Optional[str] = None,
    ) -> InviteCreated:
        """Invite a guest: a link with a key of its own that publishes only this guest's camera and microphone, as the source guest-<id>, and plays only this guest's return, the programme picture with everyone's sound but theirs. Answers the link and a QR code. It lasts a day unless expires_in_secs says otherwise."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if base is not None:
            params["base"] = base
        if expires_in_secs is not None:
            params["expires_in_secs"] = expires_in_secs
        if id is not None:
            params["id"] = id
        return await self._call("guest.invite.create", params)

    async def guest_invite_link(
        self,
        id: str,
    ) -> InviteLink:
        """An invite's link and QR code again, to copy or show."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("guest.invite.link", params)

    async def guest_invite_list(
        self,
    ) -> GuestList:
        """Every invite, without its key: the guest's name, when it runs out, whether they are invited, joining, live or gone, their source and return bus, and talkback."""
        params: Dict[str, Any] = {}
        return await self._call("guest.invite.list", params)

    async def guest_invite_revoke(
        self,
        id: str,
    ) -> InviteRevoked:
        """Take an invite back. The guest's stream and return end at once, their source leaves every scene, and the link lets nobody in again."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("guest.invite.revoke", params)

    async def guest_talkback_set(
        self,
        on: bool,
        *,
        guest: Optional[str] = None,
        source: Optional[str] = None,
    ) -> GuestList:
        """Talk to one guest, or every guest that has joined, off air: on adds the talkback source to their return, off takes it out. The talkback source is kept muted on the programme. source picks another input to talk with."""
        params: Dict[str, Any] = {}
        params["on"] = on
        if guest is not None:
            params["guest"] = guest
        if source is not None:
            params["source"] = source
        return await self._call("guest.talkback.set", params)

    async def headend_channel_add(
        self,
        channels: List[HeadendChannel],
        *,
        dry_run: Optional[bool] = None,
    ) -> ChannelChange:
        """Add channels: each a direct show with its input (UDP or RTP multicast or unicast MPEG-TS with a program, SRT, RTMP, RTSP, HLS or a file, and a backup), a profile (copy, a built in or saved one, or custom), its HLS output and any pushes. Checked and priced by show.add_many's dry run first; with dry_run nothing is made. Kept by the station across restarts."""
        params: Dict[str, Any] = {}
        params["channels"] = channels
        if dry_run is not None:
            params["dry_run"] = dry_run
        return await self._call("headend.channel.add", params)

    async def headend_channel_bulk(
        self,
        names: List[str],
        *,
        custom: Optional[Union[TranscodeProfile, None]] = None,
        enabled: Optional[bool] = None,
        gpu: Optional[Union[GpuPick, None]] = None,
        interface: Optional[str] = None,
        profile: Optional[str] = None,
        video_overrides: Optional[Union[VideoWant, None]] = None,
    ) -> ChannelChange:
        """The same change to many channels at once: a profile (or custom settings), enabled, or the network card every multicast input joins on."""
        params: Dict[str, Any] = {}
        params["names"] = names
        if custom is not None:
            params["custom"] = custom
        if enabled is not None:
            params["enabled"] = enabled
        if gpu is not None:
            params["gpu"] = gpu
        if interface is not None:
            params["interface"] = interface
        if profile is not None:
            params["profile"] = profile
        if video_overrides is not None:
            params["video_overrides"] = video_overrides
        return await self._call("headend.channel.bulk", params)

    async def headend_channel_follow(
        self,
        names: List[str],
    ) -> ChannelChange:
        """Give channels taken over from the followed Flussonic config back to it: the station stops keeping them and runs them as the file says."""
        params: Dict[str, Any] = {}
        params["names"] = names
        return await self._call("headend.channel.follow", params)

    async def headend_channel_list(
        self,
    ) -> HeadendSetup:
        """Every headend channel: the ones the station keeps (set up here, or imported), then the streams of the Flussonic config it follows, each with its input, profile, HLS settings, outputs and the show it runs as. Also every transcode profile, built in and saved, and the video encoders this machine has."""
        params: Dict[str, Any] = {}
        return await self._call("headend.channel.list", params)

    async def headend_channel_remove(
        self,
        names: List[str],
    ) -> ChannelChange:
        """Remove channels and their shows. A stream of the followed Flussonic config is hidden from it, not deleted from the file; headend.channel.follow brings it back."""
        params: Dict[str, Any] = {}
        params["names"] = names
        return await self._call("headend.channel.remove", params)

    async def headend_channel_update(
        self,
        channel: HeadendChannel,
        name: str,
    ) -> ChannelChange:
        """Replace one channel whole. Only a change of input, profile or outputs makes its show again; a title or enabled moves in place. A stream of the followed Flussonic config is taken over: the station keeps it from then on and the file's later edits to it are not applied until headend.channel.follow."""
        params: Dict[str, Any] = {}
        params["channel"] = channel
        params["name"] = name
        return await self._call("headend.channel.update", params)

    async def headend_export(
        self,
    ) -> HeadendExport:
        """The channels the station keeps, written in Flussonic's config language, with a note for each setting Flussonic has no word for."""
        params: Dict[str, Any] = {}
        return await self._call("headend.export", params)

    async def headend_import(
        self,
        *,
        deinterlace: Optional[Union[DeinterlaceMode, None]] = None,
        deviceid: Optional[Union[DeviceIdMode, None]] = None,
        dry_run: Optional[bool] = None,
        path: Optional[str] = None,
        text: Optional[str] = None,
    ) -> HeadendImportReport:
        """Make a Flussonic config into headend channels the station keeps, one per stream, each a show without compositing with its input, one HLS output and the transcoder line as its rendition, editable afterwards like any channel set up here. Takes the config's text or a path on the station's machine. A dry run, the default, answers the report (every stream, every line not carried, what the shows would cost) and makes nothing."""
        params: Dict[str, Any] = {}
        if deinterlace is not None:
            params["deinterlace"] = deinterlace
        if deviceid is not None:
            params["deviceid"] = deviceid
        if dry_run is not None:
            params["dry_run"] = dry_run
        if path is not None:
            params["path"] = path
        if text is not None:
            params["text"] = text
        return await self._call("headend.import", params)

    async def headend_profile_remove(
        self,
        id: str,
        *,
        move_to: Optional[str] = None,
    ) -> ProfileChange:
        """Remove a saved profile. One some channel takes is refused unless move_to names the profile those channels take instead."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if move_to is not None:
            params["move_to"] = move_to
        return await self._call("headend.profile.remove", params)

    async def headend_profile_save(
        self,
        profile: TranscodeProfile,
    ) -> ProfileChange:
        """Save a transcode profile (codec, size and fit, bitrate, keyframes, deinterlace, the encoder on the GPU or the CPU, sound codec, bitrate and tracks), new or changed. Every channel that takes it follows the change."""
        params: Dict[str, Any] = {}
        params["profile"] = profile
        return await self._call("headend.profile.save", params)

    async def headend_scan(
        self,
        uri: str,
        *,
        interface: Optional[str] = None,
        wait_ms: Optional[int] = None,
    ) -> ScanResult:
        """Listen to a multiplex (a multicast group and port, and the card) for a few seconds and list its programs: number, name and provider from the SDT, the PMT's streams, and the picture size, frame rate, sound codecs, channels and languages each one sent. Then add the ones wanted with headend.channel.add."""
        params: Dict[str, Any] = {}
        params["uri"] = uri
        if interface is not None:
            params["interface"] = interface
        if wait_ms is not None:
            params["wait_ms"] = wait_ms
        return await self._call("headend.scan", params)

    async def headend_status(
        self,
    ) -> HeadendStatus:
        """Whether this station follows a Flussonic config, which file, where Flussonic's URLs and API answer, and how many of its streams run as shows."""
        params: Dict[str, Any] = {}
        return await self._call("headend.status", params)

    async def hls_sign(
        self,
        output: str,
        *,
        ip: Optional[str] = None,
        ttl_secs: Optional[int] = None,
    ) -> SignedLink:
        """A viewer link to one HLS output that stops working after a time, and can be held to one address."""
        params: Dict[str, Any] = {}
        params["output"] = output
        if ip is not None:
            params["ip"] = ip
        if ttl_secs is not None:
            params["ttl_secs"] = ttl_secs
        return await self._call("hls.sign", params)

    async def log_gst(
        self,
        categories: str,
        *,
        duration_secs: Optional[int] = None,
        instance: Optional[str] = None,
    ) -> LogGstResult:
        """Raise GStreamer's own debug categories for a while, then let them fall back on their own."""
        params: Dict[str, Any] = {}
        params["categories"] = categories
        if duration_secs is not None:
            params["duration_secs"] = duration_secs
        if instance is not None:
            params["instance"] = instance
        return await self._call("log.gst", params)

    async def log_levels(
        self,
    ) -> Dict[str, Any]:
        """Every log level override in force, and the GStreamer categories still raised."""
        params: Dict[str, Any] = {}
        return await self._call("log.levels", params)

    async def log_set(
        self,
        level: str,
        *,
        instance: Optional[str] = None,
        target: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Change one instance's or one module's log level while the mixer runs."""
        params: Dict[str, Any] = {}
        params["level"] = level
        if instance is not None:
            params["instance"] = instance
        if target is not None:
            params["target"] = target
        return await self._call("log.set", params)

    async def lut_import(
        self,
        path: str,
        *,
        name: Optional[str] = None,
        title: Optional[str] = None,
    ) -> LutImported:
        """Import a .cube, .3dl or PNG LUT from the mixer's machine or the media library into the LUT library."""
        params: Dict[str, Any] = {}
        params["path"] = path
        if name is not None:
            params["name"] = name
        if title is not None:
            params["title"] = title
        return await self._call("lut.import", params)

    async def lut_list(
        self,
        *,
        group: Optional[str] = None,
    ) -> LutList:
        """Every LUT the mixer has (camera conversions, built in looks, imported ones) and the saved presets."""
        params: Dict[str, Any] = {}
        if group is not None:
            params["group"] = group
        return await self._call("lut.list", params)

    async def lut_preset_remove(
        self,
        name: str,
    ) -> Dict[str, Any]:
        """Delete a saved preset."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("lut.preset.remove", params)

    async def lut_preset_save(
        self,
        name: str,
        *,
        amount: Optional[float] = None,
        brightness: Optional[float] = None,
        contrast: Optional[float] = None,
        gamma: Optional[float] = None,
        hue_shift: Optional[float] = None,
        lut: Optional[str] = None,
        saturation: Optional[float] = None,
        tint: Optional[float] = None,
        title: Optional[str] = None,
        warmth: Optional[float] = None,
    ) -> LutPreset:
        """Save a look under a name: a LUT, how much of it, and a colour correction before it."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if amount is not None:
            params["amount"] = amount
        if brightness is not None:
            params["brightness"] = brightness
        if contrast is not None:
            params["contrast"] = contrast
        if gamma is not None:
            params["gamma"] = gamma
        if hue_shift is not None:
            params["hue_shift"] = hue_shift
        if lut is not None:
            params["lut"] = lut
        if saturation is not None:
            params["saturation"] = saturation
        if tint is not None:
            params["tint"] = tint
        if title is not None:
            params["title"] = title
        if warmth is not None:
            params["warmth"] = warmth
        return await self._call("lut.preset.save", params)

    async def lut_preview(
        self,
        *,
        amount: Optional[float] = None,
        luts: Optional[List[str]] = None,
        presets: Optional[List[str]] = None,
        source: Optional[str] = None,
        width: Optional[int] = None,
    ) -> LutPreviews:
        """Small JPEG pictures of looks on a source, or on a test card, for a picker."""
        params: Dict[str, Any] = {}
        if amount is not None:
            params["amount"] = amount
        if luts is not None:
            params["luts"] = luts
        if presets is not None:
            params["presets"] = presets
        if source is not None:
            params["source"] = source
        if width is not None:
            params["width"] = width
        return await self._call("lut.preview", params)

    async def lut_remove(
        self,
        name: str,
    ) -> Dict[str, Any]:
        """Delete an imported LUT. The built in ones cannot be deleted."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("lut.remove", params)

    async def machine_status(
        self,
    ) -> MachineStatus:
        """The machine itself: its name, cores, CPU use of every process, memory, how long it and this process have been up, and its load average."""
        params: Dict[str, Any] = {}
        return await self._call("machine.status", params)

    async def media_convert(
        self,
        name: str,
    ) -> ConversionState:
        """Transcode a library file to a web safe copy, in the background."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("media.convert", params)

    async def media_folder_add(
        self,
        *,
        name: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Make a folder in the media library, inside another when the name has a / in it."""
        params: Dict[str, Any] = {}
        if name is not None:
            params["name"] = name
        return await self._call("media.folder.add", params)

    async def media_folder_list(
        self,
    ) -> MediaFolders:
        """Every folder in the media library with how many files are in it, and every tag in use."""
        params: Dict[str, Any] = {}
        return await self._call("media.folder.list", params)

    async def media_folder_move(
        self,
        *,
        force: Optional[bool] = None,
        into: Optional[str] = None,
        name: Optional[str] = None,
        to: Optional[str] = None,
    ) -> MediaMoved:
        """Rename a media folder, move it into another folder or to the top, or both. Sources using its files follow."""
        params: Dict[str, Any] = {}
        if force is not None:
            params["force"] = force
        if into is not None:
            params["into"] = into
        if name is not None:
            params["name"] = name
        if to is not None:
            params["to"] = to
        return await self._call("media.folder.move", params)

    async def media_folder_remove(
        self,
        *,
        contents: Optional[str] = None,
        force: Optional[bool] = None,
        name: Optional[str] = None,
    ) -> MediaMoved:
        """Remove a media folder, moving what is in it up a level or to the top first. No file is deleted."""
        params: Dict[str, Any] = {}
        if contents is not None:
            params["contents"] = contents
        if force is not None:
            params["force"] = force
        if name is not None:
            params["name"] = name
        return await self._call("media.folder.remove", params)

    async def media_list(
        self,
        *,
        folder: Optional[str] = None,
        query: Optional[str] = None,
        subfolders: Optional[bool] = None,
        tag: Any = None,
    ) -> MediaListing:
        """The clips in the library, with durations, whether each has audio, its folder and its tags. Narrow it by folder, tag or words."""
        params: Dict[str, Any] = {}
        if folder is not None:
            params["folder"] = folder
        if query is not None:
            params["query"] = query
        if subfolders is not None:
            params["subfolders"] = subfolders
        if tag is not None:
            params["tag"] = tag
        return await self._call("media.list", params)

    async def media_move(
        self,
        *,
        folder: Optional[str] = None,
        force: Optional[bool] = None,
        name: Optional[str] = None,
        names: Optional[List[str]] = None,
        new_name: Optional[str] = None,
    ) -> MediaMoved:
        """Move library files into another folder, or rename one, on disk. Sources using them follow."""
        params: Dict[str, Any] = {}
        if folder is not None:
            params["folder"] = folder
        if force is not None:
            params["force"] = force
        if name is not None:
            params["name"] = name
        if names is not None:
            params["names"] = names
        if new_name is not None:
            params["new_name"] = new_name
        return await self._call("media.move", params)

    async def media_remove(
        self,
        name: str,
    ) -> Dict[str, Any]:
        """Delete a library file and its converted copy. Refused while it is a live source."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("media.remove", params)

    async def media_tag(
        self,
        *,
        add_tags: Any = None,
        name: Optional[str] = None,
        names: Optional[List[str]] = None,
        remove_tags: Any = None,
        tags: Any = None,
    ) -> List[MediaTagged]:
        """Change the tags of one library file or several: replace them, add some, or take some off."""
        params: Dict[str, Any] = {}
        if add_tags is not None:
            params["add_tags"] = add_tags
        if name is not None:
            params["name"] = name
        if names is not None:
            params["names"] = names
        if remove_tags is not None:
            params["remove_tags"] = remove_tags
        if tags is not None:
            params["tags"] = tags
        return await self._call("media.tag", params)

    async def media_upload(
        self,
    ) -> Dict[str, Any]:
        """Stream a file into the library. HTTP only: the body is the file."""
        params: Dict[str, Any] = {}
        return await self._call("media.upload", params)

    async def network_share(
        self,
        enabled: bool,
    ) -> RestartAnswer:
        """Let phones and other computers on the same network reach this mixer (enabled: true), or keep it to this computer (false). The address is fixed while the mixer runs, so this restarts it on the same port and the programme is off air for a few seconds: under the desktop app, or under a supervisor when the address comes from the config file. Otherwise it answers restarting: false and says why. Refused on a mixer with no control token."""
        params: Dict[str, Any] = {}
        params["enabled"] = enabled
        return await self._call("network.share", params)

    async def node_discover(
        self,
        *,
        timeout_ms: Optional[int] = None,
    ) -> DiscoverAnswer:
        """Look for nodes on the local network over mDNS. A network without multicast finds nothing and the [nodes] table in the config is the way there."""
        params: Dict[str, Any] = {}
        if timeout_ms is not None:
            params["timeout_ms"] = timeout_ms
        return await self._call("node.discover", params)

    async def node_enrol(
        self,
        name: str,
        *,
        address: Optional[str] = None,
        ttl_secs: Optional[int] = None,
    ) -> Dict[str, Any]:
        """Mint a one time enrolment token for a node. The answer carries the command to run on the other machine. The token is good for one enrolment and expires."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if address is not None:
            params["address"] = address
        if ttl_secs is not None:
            params["ttl_secs"] = ttl_secs
        return await self._call("node.enrol", params)

    async def node_get(
        self,
        id: str,
    ) -> NodeView:
        """One node: its clock offset, how long since its last heartbeat, the plugins it has, and the instances it is hosting."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("node.get", params)

    async def node_list(
        self,
    ) -> NodeListing:
        """Every node this core knows about: the ones connected now, the ones that have gone quiet, and the ones the config expects that have never dialled in."""
        params: Dict[str, Any] = {}
        return await self._call("node.list", params)

    async def node_remove(
        self,
        id: str,
    ) -> Dict[str, Any]:
        """Forget a node. Its bridge is closed, every token minted for a plugin on it is revoked, and its certificate stops working. Sources placed on it go to the slate until they are moved or the node enrols again."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("node.remove", params)

    async def output_add(
        self,
        id: str,
        *,
        policy: Optional[str] = None,
        rendition: Optional[Dict[str, Any]] = None,
        uri: Optional[str] = None,
        **extra: Any,
    ) -> OutputStatus:
        """Send the programme to another destination. The encoder is shared, so adding one costs nothing on air."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if policy is not None:
            params["policy"] = policy
        if rendition is not None:
            params["rendition"] = rendition
        if uri is not None:
            params["uri"] = uri
        params.update(extra)
        return await self._call("output.add", params)

    async def output_get(
        self,
        id: str,
    ) -> OutputStatus:
        """One destination."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("output.get", params)

    async def output_list(
        self,
    ) -> List[OutputStatus]:
        """Every destination, with its state, reconnect count and how much is buffered."""
        params: Dict[str, Any] = {}
        return await self._call("output.list", params)

    async def output_reconnect(
        self,
        id: str,
    ) -> OutputStatus:
        """Drop and re-establish one destination's connection now, without waiting for its reconnect policy."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("output.reconnect", params)

    async def output_remove(
        self,
        id: str,
    ) -> Dict[str, Any]:
        """Stop sending to a destination and forget it. Other outputs are unaffected."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("output.remove", params)

    async def output_set(
        self,
        id: str,
        *,
        policy: Optional[str] = None,
        queue_secs: Optional[float] = None,
        rendition: Optional[Dict[str, Any]] = None,
        uri: Optional[str] = None,
        **extra: Any,
    ) -> OutputStatus:
        """Change a destination in place: a new address with a new stream key, a new reconnect policy, a deeper outage buffer. The address is write only, so a client that only wants the buffer never has to hold the key."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if policy is not None:
            params["policy"] = policy
        if queue_secs is not None:
            params["queue_secs"] = queue_secs
        if rendition is not None:
            params["rendition"] = rendition
        if uri is not None:
            params["uri"] = uri
        params.update(extra)
        return await self._call("output.set", params)

    async def output_start(
        self,
        id: str,
    ) -> OutputStatus:
        """Send to a stopped destination again, with the address and key it kept."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("output.start", params)

    async def output_stop(
        self,
        id: str,
    ) -> OutputStatus:
        """Stop sending the programme to one destination and keep it, address, key and all, for output.start. Viewers on that platform see the stream end."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("output.stop", params)

    async def path_create(
        self,
        name: str,
        parent: str,
    ) -> PathListing:
        """Make one new folder inside a folder path.list shows, and list it. A folder that is already there is listed rather than refused."""
        params: Dict[str, Any] = {}
        params["name"] = name
        params["parent"] = parent
        return await self._call("path.create", params)

    async def path_list(
        self,
        *,
        path: Optional[str] = None,
    ) -> PathListing:
        """The folders in one folder on the mixer, on any drive, and whether each is writable, for a folder picker. The roots offer home, the mixer's own folders and each drive or mounted volume. Files and hidden folders are never shown."""
        params: Dict[str, Any] = {}
        if path is not None:
            params["path"] = path
        return await self._call("path.list", params)

    async def pipeline_clock(
        self,
    ) -> Dict[str, Any]:
        """The clock every pipeline is running against, and how far each one has got."""
        params: Dict[str, Any] = {}
        return await self._call("pipeline.clock", params)

    async def pipeline_dot(
        self,
        *,
        name: Optional[str] = None,
    ) -> PipelineDot:
        """One pipeline as a graphviz graph: every element, every pad and the caps negotiated between them."""
        params: Dict[str, Any] = {}
        if name is not None:
            params["name"] = name
        return await self._call("pipeline.dot", params)

    async def pipeline_latency(
        self,
        *,
        name: Optional[str] = None,
    ) -> Dict[str, Any]:
        """How much delay one pipeline is carrying, and which stage put it there."""
        params: Dict[str, Any] = {}
        if name is not None:
            params["name"] = name
        return await self._call("pipeline.latency", params)

    async def pipeline_list(
        self,
    ) -> Dict[str, Any]:
        """Every pipeline running right now, by the name the other pipeline methods accept."""
        params: Dict[str, Any] = {}
        return await self._call("pipeline.list", params)

    async def pipeline_queues(
        self,
        *,
        name: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Every queue in one pipeline with how full it is, fullest first. A queue that stays full is where the trouble is."""
        params: Dict[str, Any] = {}
        if name is not None:
            params["name"] = name
        return await self._call("pipeline.queues", params)

    async def plugin_add(
        self,
        source: str,
    ) -> PluginRecord:
        """Install a plugin, while live, from any source form: a GitHub release (owner/repo), a git URL, cargo:, npm:, pypi:, a local directory, or a bare name looked up in the marketplaces this mixer knows. The signature and the api level are checked before anything is copied."""
        params: Dict[str, Any] = {}
        params["source"] = source
        return await self._call("plugin.add", params)

    async def plugin_describe(
        self,
        id: str,
    ) -> PluginDescription:
        """One plugin in full: its manifest, the settings schema of every provide, and the description from each SKILL.md."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("plugin.describe", params)

    async def plugin_disable(
        self,
        id: str,
    ) -> PluginRecord:
        """Turn a plugin off without uninstalling it. It registers nothing and runs no process until it is enabled again."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("plugin.disable", params)

    async def plugin_enable(
        self,
        id: str,
    ) -> PluginRecord:
        """Turn a plugin back on. It registers what it declares and its instances start."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("plugin.enable", params)

    async def plugin_gallery(
        self,
        *,
        refresh: Optional[bool] = None,
    ) -> Gallery:
        """Every plugin the marketplaces list, once each, with its pictures, stars, downloads and tier, whether it is installed here, and whether it runs on this machine. Install one by passing its `install` to plugin.add. The community index is read by default; a copy younger than ten minutes is used as it is, and the last copy is used when the network is not there."""
        params: Dict[str, Any] = {}
        if refresh is not None:
            params["refresh"] = refresh
        return await self._call("plugin.gallery", params)

    async def plugin_list(
        self,
    ) -> PluginListing:
        """Every plugin installed, with what it provides and what each running instance is costing in cpu, memory, latency, dropped buffers and restarts."""
        params: Dict[str, Any] = {}
        return await self._call("plugin.list", params)

    async def plugin_reload(
        self,
        id: str,
    ) -> PluginRecord:
        """Read a plugin's directory again and swap its running instances one at a time, with the freeze frame covering each."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("plugin.reload", params)

    async def plugin_remove(
        self,
        id: str,
    ) -> PluginRemoved:
        """Uninstall a plugin and unwind everything it registered: its provides, its tools, its panels, its hooks and its discovery matchers."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("plugin.remove", params)

    async def plugin_search(
        self,
        *,
        term: Optional[str] = None,
    ) -> SearchResults:
        """Search every marketplace this mixer knows for a plugin, by name, description or kind. Answers what `gmx plugin add <name>` would install."""
        params: Dict[str, Any] = {}
        if term is not None:
            params["term"] = term
        return await self._call("plugin.search", params)

    async def plugin_settings_get(
        self,
        id: str,
    ) -> PluginSettings:
        """A plugin's settings as they stand, with its schema beside them."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("plugin.settings.get", params)

    async def plugin_settings_set(
        self,
        id: str,
        *,
        settings: Optional[Dict[str, Any]] = None,
    ) -> PluginSettings:
        """Change a plugin's settings. A plugin that cannot take a change while running says so rather than being restarted behind your back."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if settings is not None:
            params["settings"] = settings
        return await self._call("plugin.settings.set", params)

    async def plugin_stats(
        self,
    ) -> StatsListing:
        """Per instance cpu, memory, media latency, dropped buffers and restarts, refreshed once a second."""
        params: Dict[str, Any] = {}
        return await self._call("plugin.stats", params)

    async def plugin_update(
        self,
        id: str,
        *,
        source: Optional[str] = None,
    ) -> PluginUpdated:
        """Fetch a newer build of a plugin, install it beside the one that is running, and prove it starts. A build that does not answer `initialize` within ten seconds is rolled back and the plugin that was working stays working."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if source is not None:
            params["source"] = source
        return await self._call("plugin.update", params)

    async def presence_list(
        self,
    ) -> PresenceList:
        """Every client connected to /rpc: its client id, token, label, device, the scene it says it is editing and when it connected. `you` marks the caller."""
        params: Dict[str, Any] = {}
        return await self._call("presence.list", params)

    async def presence_set(
        self,
        *,
        label: Optional[str] = None,
        scene: Optional[str] = None,
    ) -> PresenceList:
        """Tell everybody else which scene this connection is editing, or none, and optionally a name for the device. Changes nothing on air."""
        params: Dict[str, Any] = {}
        if label is not None:
            params["label"] = label
        if scene is not None:
            params["scene"] = scene
        return await self._call("presence.set", params)

    async def preset_apply(
        self,
        name: str,
        *,
        dry_run: Optional[bool] = None,
        force: Optional[bool] = None,
        keep_sources: Optional[bool] = None,
    ) -> ApplyResult:
        """Put a preset on this core: its config, its scenes, its layout, its theme and its gallery mode. Pass dry_run to get the plan and write nothing."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if dry_run is not None:
            params["dry_run"] = dry_run
        if force is not None:
            params["force"] = force
        if keep_sources is not None:
            params["keep_sources"] = keep_sources
        return await self._call("preset.apply", params)

    async def preset_list(
        self,
    ) -> Dict[str, Any]:
        """Every preset this core can apply: the six built in, plus anything installed beside the binary or under ~/.godwinmix/presets."""
        params: Dict[str, Any] = {}
        return await self._call("preset.list", params)

    async def preset_save(
        self,
        name: str,
        *,
        out: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Turn this core's working setup into a preset directory somebody else can apply. Stream keys and the control token are replaced with placeholders."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if out is not None:
            params["out"] = out
        return await self._call("preset.save", params)

    async def preview_close(
        self,
        target: str,
    ) -> PreviewClosed:
        """Give up a raw frame socket. The socket goes when the last holder closes it."""
        params: Dict[str, Any] = {}
        params["target"] = target
        return await self._call("preview.close", params)

    async def preview_open(
        self,
        target: str,
    ) -> PreviewSocket:
        """Open a raw frame socket on this machine for a source or the programme, and answer with its path. No encode anywhere: a client on the same host reads the frames the mixer already has. Close it with preview.close."""
        params: Dict[str, Any] = {}
        params["target"] = target
        return await self._call("preview.open", params)

    async def program_get(
        self,
    ) -> ProgramState:
        """What is on air, the programme running time, and what revert would go back to."""
        params: Dict[str, Any] = {}
        return await self._call("program.get", params)

    async def program_golive(
        self,
        url: str,
        *,
        id: Optional[str] = None,
        rtmp: Optional[str] = None,
        superimpose: Optional[str] = None,
    ) -> GoLiveResult:
        """One call to put a web page on air: add the page, add the destination, and take the page as soon as it renders."""
        params: Dict[str, Any] = {}
        params["url"] = url
        if id is not None:
            params["id"] = id
        if rtmp is not None:
            params["rtmp"] = rtmp
        if superimpose is not None:
            params["superimpose"] = superimpose
        return await self._call("program.golive", params)

    async def program_history(
        self,
        *,
        limit: Optional[int] = None,
    ) -> List[TakeRecord]:
        """The last hundred takes, newest first, with the token that asked for each."""
        params: Dict[str, Any] = {}
        if limit is not None:
            params["limit"] = limit
        return await self._call("program.history", params)

    async def program_key_list(
        self,
    ) -> KeyListing:
        """The downstream keys on air, bottom first."""
        params: Dict[str, Any] = {}
        return await self._call("program.key.list", params)

    async def program_key_set(
        self,
        on: bool,
        scene: str,
        *,
        transition: Optional[Union[Transition, None]] = None,
    ) -> KeyListing:
        """Put a scene on air as a downstream key, above whatever is taken, or take it off."""
        params: Dict[str, Any] = {}
        params["on"] = on
        params["scene"] = scene
        if transition is not None:
            params["transition"] = transition
        return await self._call("program.key.set", params)

    async def program_revert(
        self,
    ) -> ProgramState:
        """Take back to the shot before this one."""
        params: Dict[str, Any] = {}
        return await self._call("program.revert", params)

    async def program_take(
        self,
        *,
        at_running_time_ms: Optional[int] = None,
        scene: Optional[str] = None,
        source: Optional[str] = None,
        transition: Optional[Union[Transition, None]] = None,
    ) -> ProgramState:
        """Put a scene or a source on programme. The cut is instant and the outgoing stream is not disturbed."""
        params: Dict[str, Any] = {}
        if at_running_time_ms is not None:
            params["at_running_time_ms"] = at_running_time_ms
        if scene is not None:
            params["scene"] = scene
        if source is not None:
            params["source"] = source
        if transition is not None:
            params["transition"] = transition
        return await self._call("program.take", params)

    async def program_thumbnail(
        self,
        *,
        width: Optional[int] = None,
    ) -> Dict[str, Any]:
        """What is on air as a small JPEG in base64, {jpeg, width, height, at_ms}, or {pending: true} while the first picture is on its way. An ask keeps one picture a second coming for ten seconds; nothing runs between asks."""
        params: Dict[str, Any] = {}
        if width is not None:
            params["width"] = width
        return await self._call("program.thumbnail", params)

    async def program_transitions(
        self,
    ) -> TransitionCatalogue:
        """Every transition a take may name on this core, with the params each reads, and what an item's enter and exit may be."""
        params: Dict[str, Any] = {}
        return await self._call("program.transitions", params)

    async def project_export(
        self,
        *,
        include_media: Optional[bool] = None,
        include_secrets: Optional[bool] = None,
        name: Optional[str] = None,
        page: Any = None,
    ) -> Dict[str, Any]:
        """This mixer as one project file: settings, sources, outputs and renditions, channels, scenes, the page's layout, and its clips by name and size. Keys only with include_secrets."""
        params: Dict[str, Any] = {}
        if include_media is not None:
            params["include_media"] = include_media
        if include_secrets is not None:
            params["include_secrets"] = include_secrets
        if name is not None:
            params["name"] = name
        if page is not None:
            params["page"] = page
        return await self._call("project.export", params)

    async def project_import(
        self,
        file: Any,
        *,
        dry_run: Optional[bool] = None,
        machine: Optional[bool] = None,
        mode: Optional[Mode] = None,
    ) -> Report:
        """Open a project file: answers with what it would change (dry_run is true unless false is sent), then replaces this mixer's setup or merges beside it. Says which settings wait for a restart."""
        params: Dict[str, Any] = {}
        params["file"] = file
        if dry_run is not None:
            params["dry_run"] = dry_run
        if machine is not None:
            params["machine"] = machine
        if mode is not None:
            params["mode"] = mode
        return await self._call("project.import", params)

    async def prompter_get(
        self,
    ) -> PrompterState:
        """The prompter now: the script on it, its rows and markers, the position at at_ms on the mixer's clock, the speed in rows a second, whether it plays, and the look."""
        params: Dict[str, Any] = {}
        return await self._call("prompter.get", params)

    async def prompter_load(
        self,
        id: str,
        *,
        play: Optional[bool] = None,
    ) -> PrompterState:
        """Put a script on the prompter, at the top and paused unless play is true."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if play is not None:
            params["play"] = play
        return await self._call("prompter.load", params)

    async def prompter_pause(
        self,
    ) -> PrompterState:
        """Stop the prompter where it is."""
        params: Dict[str, Any] = {}
        return await self._call("prompter.pause", params)

    async def prompter_play(
        self,
        *,
        speed: Optional[float] = None,
    ) -> PrompterState:
        """Start the prompter scrolling, at speed when given. From the end it starts again at the top."""
        params: Dict[str, Any] = {}
        if speed is not None:
            params["speed"] = speed
        return await self._call("prompter.play", params)

    async def prompter_rows(
        self,
    ) -> RowsAnswer:
        """The script on the prompter broken into rows at line_chars, the unit every position is counted in. A screen asks again when updated_ms or line_chars changes."""
        params: Dict[str, Any] = {}
        return await self._call("prompter.rows", params)

    async def prompter_script_get(
        self,
        id: str,
    ) -> Script:
        """One prompter script with its text."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("prompter.script.get", params)

    async def prompter_script_list(
        self,
    ) -> ScriptList:
        """Every prompter script kept on the station, with its title, size and markers, and which one is on the prompter. Without the text."""
        params: Dict[str, Any] = {}
        return await self._call("prompter.script.list", params)

    async def prompter_script_remove(
        self,
        id: str,
    ) -> ScriptChanged:
        """Forget a prompter script. When it is on the prompter the screens go empty."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("prompter.script.remove", params)

    async def prompter_script_save(
        self,
        text: str,
        title: str,
        *,
        id: Optional[str] = None,
    ) -> Script:
        """Make a prompter script or replace the one with the same id. A line starting with # is a marker; *word* is italic and **word** bold. Saving the script on the prompter changes every screen at once and keeps the place."""
        params: Dict[str, Any] = {}
        params["text"] = text
        params["title"] = title
        if id is not None:
            params["id"] = id
        return await self._call("prompter.script.save", params)

    async def prompter_seek(
        self,
        *,
        by: Optional[float] = None,
        fraction: Optional[float] = None,
        marker: Optional[str] = None,
        row: Optional[float] = None,
        step: Optional[int] = None,
    ) -> PrompterState:
        """Move the prompter: to a row, to a fraction of the way through, to a marker by name or number, a number of markers on or back (step), or a number of rows (by)."""
        params: Dict[str, Any] = {}
        if by is not None:
            params["by"] = by
        if fraction is not None:
            params["fraction"] = fraction
        if marker is not None:
            params["marker"] = marker
        if row is not None:
            params["row"] = row
        if step is not None:
            params["step"] = step
        return await self._call("prompter.seek", params)

    async def prompter_set(
        self,
        *,
        cue: Optional[float] = None,
        line_chars: Optional[int] = None,
        margin: Optional[float] = None,
        mirror: Optional[bool] = None,
    ) -> PrompterState:
        """Change how the text looks on every screen: line_chars (the text size, as characters a row), margin, mirror and the cue line. Only what is named changes."""
        params: Dict[str, Any] = {}
        if cue is not None:
            params["cue"] = cue
        if line_chars is not None:
            params["line_chars"] = line_chars
        if margin is not None:
            params["margin"] = margin
        if mirror is not None:
            params["mirror"] = mirror
        return await self._call("prompter.set", params)

    async def prompter_speed(
        self,
        *,
        by: Optional[float] = None,
        speed: Optional[float] = None,
    ) -> PrompterState:
        """Set the speed in rows a second (speed), or change it (by). Negative scrolls back. The screens carry on from where they are, so it can be sent as often as wanted."""
        params: Dict[str, Any] = {}
        if by is not None:
            params["by"] = by
        if speed is not None:
            params["speed"] = speed
        return await self._call("prompter.speed", params)

    async def rendition_plan(
        self,
        *,
        scope: Optional[str] = None,
    ) -> PlanView:
        """What the planner built for every output that asked for a rendition: each node, what it serves, which encoder and why, and the totals."""
        params: Dict[str, Any] = {}
        if scope is not None:
            params["scope"] = scope
        return await self._call("rendition.plan", params)

    async def rendition_presets(
        self,
    ) -> PresetsResult:
        """Every rendition preset, priced on this machine by the governor. One this machine cannot make says so, with why."""
        params: Dict[str, Any] = {}
        return await self._call("rendition.presets", params)

    async def replay_event_delete(
        self,
        id: str,
    ) -> EventIdRequest:
        """Forget a replay event. The recording it pointed at is not touched."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("replay.event.delete", params)

    async def replay_event_list(
        self,
    ) -> EventList:
        """Every replay event, oldest first."""
        params: Dict[str, Any] = {}
        return await self._call("replay.event.list", params)

    async def replay_event_rename(
        self,
        id: str,
        name: str,
    ) -> ReplayEvent:
        """Give a replay event a name."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["name"] = name
        return await self._call("replay.event.rename", params)

    async def replay_get(
        self,
    ) -> ReplayStatus:
        """Whether replay is on, each angle's buffer depth and size, and every event."""
        params: Dict[str, Any] = {}
        return await self._call("replay.get", params)

    async def replay_mark(
        self,
        *,
        angle: Optional[str] = None,
        name: Optional[str] = None,
        point: Optional[Union[MarkPoint, None]] = None,
        seconds: Optional[float] = None,
    ) -> ReplayEvent:
        """Set an in point (now, or `seconds` ago) or an out point, or make an event of the last `seconds`."""
        params: Dict[str, Any] = {}
        if angle is not None:
            params["angle"] = angle
        if name is not None:
            params["name"] = name
        if point is not None:
            params["point"] = point
        if seconds is not None:
            params["seconds"] = seconds
        return await self._call("replay.mark", params)

    async def replay_play(
        self,
        *,
        angle: Optional[str] = None,
        event: Optional[str] = None,
        seconds: Optional[float] = None,
        source: Optional[str] = None,
        speed: Optional[float] = None,
        take: Optional[bool] = None,
        transition: Optional[Union[Transition, None]] = None,
    ) -> PlayStatus:
        """Play an event, or the last seconds of an angle, on a replay source, added if it is not there."""
        params: Dict[str, Any] = {}
        if angle is not None:
            params["angle"] = angle
        if event is not None:
            params["event"] = event
        if seconds is not None:
            params["seconds"] = seconds
        if source is not None:
            params["source"] = source
        if speed is not None:
            params["speed"] = speed
        if take is not None:
            params["take"] = take
        if transition is not None:
            params["transition"] = transition
        return await self._call("replay.play", params)

    async def replay_save(
        self,
        *,
        angle: Optional[str] = None,
        event: Optional[str] = None,
        name: Optional[str] = None,
    ) -> SaveStatus:
        """Write an event, or the whole buffer of one angle, to an MP4 in the media folder, without encoding it again."""
        params: Dict[str, Any] = {}
        if angle is not None:
            params["angle"] = angle
        if event is not None:
            params["event"] = event
        if name is not None:
            params["name"] = name
        return await self._call("replay.save", params)

    async def replay_set(
        self,
        *,
        angle: Optional[str] = None,
        source: Optional[str] = None,
        speed: Optional[float] = None,
    ) -> PlayStatus:
        """Change a playing replay's angle or speed, from the frame it is on."""
        params: Dict[str, Any] = {}
        if angle is not None:
            params["angle"] = angle
        if source is not None:
            params["source"] = source
        if speed is not None:
            params["speed"] = speed
        return await self._call("replay.set", params)

    async def replay_start(
        self,
        *,
        angles: Optional[List[str]] = None,
        bitrate_kbps: Optional[int] = None,
        seconds: Optional[int] = None,
    ) -> ReplayStatus:
        """Record these angles, each the last `seconds`. Called again, it changes them in place."""
        params: Dict[str, Any] = {}
        if angles is not None:
            params["angles"] = angles
        if bitrate_kbps is not None:
            params["bitrate_kbps"] = bitrate_kbps
        if seconds is not None:
            params["seconds"] = seconds
        return await self._call("replay.start", params)

    async def replay_stop(
        self,
    ) -> ReplayStatus:
        """Stop recording, free every buffer and forget every event."""
        params: Dict[str, Any] = {}
        return await self._call("replay.stop", params)

    async def scene_add(
        self,
        name: str,
        *,
        color: Optional[str] = None,
    ) -> SceneView:
        """Make an empty scene, or one built from a set of sources."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if color is not None:
            params["color"] = color
        return await self._call("scene.add", params)

    async def scene_apply_graphic(
        self,
        graphic: str,
        *,
        frame: Optional[bool] = None,
        item: Optional[str] = None,
        play: Optional[bool] = None,
        stop: Optional[bool] = None,
        values: Optional[Dict[str, Any]] = None,
    ) -> Dict[str, Any]:
        """Fill a graphic that is on a scene, by field name, and optionally play it on or take it off. Answers with the records and, if asked, a still."""
        params: Dict[str, Any] = {}
        params["graphic"] = graphic
        if frame is not None:
            params["frame"] = frame
        if item is not None:
            params["item"] = item
        if play is not None:
            params["play"] = play
        if stop is not None:
            params["stop"] = stop
        if values is not None:
            params["values"] = values
        return await self._call("scene.apply_graphic", params)

    async def scene_apply_layout(
        self,
        layout: str,
        *,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        name: Optional[str] = None,
        scene: Optional[str] = None,
        values: Optional[Dict[str, Any]] = None,
    ) -> Dict[str, Any]:
        """Apply a layout, making a scene or reshaping one that exists. Applying onto an existing scene keeps the item ids, so the change is a ramp and not a cut."""
        params: Dict[str, Any] = {}
        params["layout"] = layout
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if name is not None:
            params["name"] = name
        if scene is not None:
            params["scene"] = scene
        if values is not None:
            params["values"] = values
        return await self._call("scene.apply_layout", params)

    async def scene_create_from(
        self,
        sources: List[str],
        *,
        layout: Optional[str] = None,
        name: Optional[str] = None,
        settings: Optional[Dict[str, Any]] = None,
    ) -> CreateFromAnswer:
        """A scene from a set of sources, laid out by the built in layout for that count (full, two-box, three-box, quad, then a grid) or by a named one. Pictures from the media library become sources, and a keyed layout such as virtual-set guesses its key colour from the camera."""
        params: Dict[str, Any] = {}
        params["sources"] = sources
        if layout is not None:
            params["layout"] = layout
        if name is not None:
            params["name"] = name
        if settings is not None:
            params["settings"] = settings
        return await self._call("scene.create_from", params)

    async def scene_duplicate(
        self,
        scene: str,
        *,
        name: Optional[str] = None,
    ) -> SceneView:
        """A copy of a scene with new ids throughout, so editing the copy cannot touch the original."""
        params: Dict[str, Any] = {}
        params["scene"] = scene
        if name is not None:
            params["name"] = name
        return await self._call("scene.duplicate", params)

    async def scene_edit_apply(
        self,
        draft: str,
        *,
        force: Optional[bool] = None,
    ) -> Dict[str, Any]:
        """Write a draft back into the live document. Refused, with what changed and who changed it, when somebody changed the scene after the draft was taken; force: true applies it anyway."""
        params: Dict[str, Any] = {}
        params["draft"] = draft
        if force is not None:
            params["force"] = force
        return await self._call("scene.edit.apply", params)

    async def scene_edit_begin(
        self,
        scene: str,
        *,
        live: Optional[bool] = None,
    ) -> DraftRecord:
        """Take a working copy of a scene. Editing is off air by default: the draft is written back on the next take of that scene, or when you apply it."""
        params: Dict[str, Any] = {}
        params["scene"] = scene
        if live is not None:
            params["live"] = live
        return await self._call("scene.edit.begin", params)

    async def scene_edit_discard(
        self,
        draft: str,
    ) -> Dict[str, Any]:
        """Throw a draft away. The live document is untouched."""
        params: Dict[str, Any] = {}
        params["draft"] = draft
        return await self._call("scene.edit.discard", params)

    async def scene_export(
        self,
        *,
        collection: Optional[str] = None,
        format: Optional[str] = None,
        path: Optional[str] = None,
    ) -> Dict[str, Any]:
        """The whole collection: as JSON, or as a zip bundle carrying its assets with a hash each, which is what you send somebody."""
        params: Dict[str, Any] = {}
        if collection is not None:
            params["collection"] = collection
        if format is not None:
            params["format"] = format
        if path is not None:
            params["path"] = path
        return await self._call("scene.export", params)

    async def scene_get(
        self,
        scene: str,
    ) -> SceneView:
        """One scene: its records and where every item actually lands on the canvas."""
        params: Dict[str, Any] = {}
        params["scene"] = scene
        return await self._call("scene.get", params)

    async def scene_graphic_list(
        self,
    ) -> GraphicListing:
        """Every graphic template this core can place, with what each one takes."""
        params: Dict[str, Any] = {}
        return await self._call("scene.graphic.list", params)

    async def scene_history_mark(
        self,
        *,
        label: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Group the changes that follow into one undo step, until the next mark. This is what makes a drag of forty moves one Ctrl+Z."""
        params: Dict[str, Any] = {}
        if label is not None:
            params["label"] = label
        return await self._call("scene.history.mark", params)

    async def scene_import(
        self,
        path: str,
    ) -> ImportedReport:
        """Read a collection bundle, a zip or the directory it unpacks to, and add its scenes to this one. Answers with a relink report for any asset that did not come across."""
        params: Dict[str, Any] = {}
        params["path"] = path
        return await self._call("scene.import", params)

    async def scene_import_obs(
        self,
        *,
        add_sources: Optional[bool] = None,
        content: Optional[str] = None,
        path: Optional[str] = None,
    ) -> ImportReport:
        """Read an OBS Studio scene collection and add its scenes to this one. Send the file's text as `content` (what a page's file picker reads) or a `path` on the mixer's machine. With `add_sources: true` the sources the scenes draw are added through source.add, and the answer says which were added and why any were not."""
        params: Dict[str, Any] = {}
        if add_sources is not None:
            params["add_sources"] = add_sources
        if content is not None:
            params["content"] = content
        if path is not None:
            params["path"] = path
        return await self._call("scene.import.obs", params)

    async def scene_item_add(
        self,
        content: Any,
        scene: str,
        *,
        draft: Optional[str] = None,
        enter: Any = None,
        exit: Any = None,
        name: Optional[str] = None,
        transform: Any = None,
        visible: Optional[bool] = None,
    ) -> Dict[str, Any]:
        """Put something on a scene's canvas. With no transform it lands in the next free cell, so a drop never needs a dialog."""
        params: Dict[str, Any] = {}
        params["content"] = content
        params["scene"] = scene
        if draft is not None:
            params["draft"] = draft
        if enter is not None:
            params["enter"] = enter
        if exit is not None:
            params["exit"] = exit
        if name is not None:
            params["name"] = name
        if transform is not None:
            params["transform"] = transform
        if visible is not None:
            params["visible"] = visible
        return await self._call("scene.item.add", params)

    async def scene_item_align(
        self,
        items: List[str],
        scene: str,
        *,
        axis: Optional[str] = None,
        cols: Optional[int] = None,
        draft: Optional[str] = None,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        edge: Optional[str] = None,
        name: Optional[str] = None,
        seq: Optional[int] = None,
        to: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Line items up on an edge: left, right, top, bottom, center-x or center-y."""
        params: Dict[str, Any] = {}
        params["items"] = items
        params["scene"] = scene
        if axis is not None:
            params["axis"] = axis
        if cols is not None:
            params["cols"] = cols
        if draft is not None:
            params["draft"] = draft
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if edge is not None:
            params["edge"] = edge
        if name is not None:
            params["name"] = name
        if seq is not None:
            params["seq"] = seq
        if to is not None:
            params["to"] = to
        return await self._call("scene.item.align", params)

    async def scene_item_arrange_grid(
        self,
        items: List[str],
        scene: str,
        *,
        axis: Optional[str] = None,
        cols: Optional[int] = None,
        draft: Optional[str] = None,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        edge: Optional[str] = None,
        name: Optional[str] = None,
        seq: Optional[int] = None,
        to: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Lay items out in a grid of `cols` columns."""
        params: Dict[str, Any] = {}
        params["items"] = items
        params["scene"] = scene
        if axis is not None:
            params["axis"] = axis
        if cols is not None:
            params["cols"] = cols
        if draft is not None:
            params["draft"] = draft
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if edge is not None:
            params["edge"] = edge
        if name is not None:
            params["name"] = name
        if seq is not None:
            params["seq"] = seq
        if to is not None:
            params["to"] = to
        return await self._call("scene.item.arrange_grid", params)

    async def scene_item_bind(
        self,
        item: str,
        param: str,
        prop: str,
        scene: str,
        *,
        draft: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Bind a geometry property to an expression over the collection's parameters, so changing a number moves everything that follows it."""
        params: Dict[str, Any] = {}
        params["item"] = item
        params["param"] = param
        params["prop"] = prop
        params["scene"] = scene
        if draft is not None:
            params["draft"] = draft
        return await self._call("scene.item.bind", params)

    async def scene_item_copy(
        self,
        item: str,
        scene: str,
        to_scene: str,
    ) -> Dict[str, Any]:
        """Copy an item into another scene. The copy keeps the transform and the filters and gets a new id."""
        params: Dict[str, Any] = {}
        params["item"] = item
        params["scene"] = scene
        params["to_scene"] = to_scene
        return await self._call("scene.item.copy", params)

    async def scene_item_cover_canvas(
        self,
        items: List[str],
        scene: str,
        *,
        axis: Optional[str] = None,
        cols: Optional[int] = None,
        draft: Optional[str] = None,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        edge: Optional[str] = None,
        name: Optional[str] = None,
        seq: Optional[int] = None,
        to: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Put items over the whole canvas, filling it and letting the overflow go."""
        params: Dict[str, Any] = {}
        params["items"] = items
        params["scene"] = scene
        if axis is not None:
            params["axis"] = axis
        if cols is not None:
            params["cols"] = cols
        if draft is not None:
            params["draft"] = draft
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if edge is not None:
            params["edge"] = edge
        if name is not None:
            params["name"] = name
        if seq is not None:
            params["seq"] = seq
        if to is not None:
            params["to"] = to
        return await self._call("scene.item.cover_canvas", params)

    async def scene_item_distribute(
        self,
        items: List[str],
        scene: str,
        *,
        axis: Optional[str] = None,
        cols: Optional[int] = None,
        draft: Optional[str] = None,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        edge: Optional[str] = None,
        name: Optional[str] = None,
        seq: Optional[int] = None,
        to: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Space items evenly between the two on the ends, horizontally or vertically."""
        params: Dict[str, Any] = {}
        params["items"] = items
        params["scene"] = scene
        if axis is not None:
            params["axis"] = axis
        if cols is not None:
            params["cols"] = cols
        if draft is not None:
            params["draft"] = draft
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if edge is not None:
            params["edge"] = edge
        if name is not None:
            params["name"] = name
        if seq is not None:
            params["seq"] = seq
        if to is not None:
            params["to"] = to
        return await self._call("scene.item.distribute", params)

    async def scene_item_filter_add(
        self,
        item: str,
        scene: str,
        type: str,
        *,
        draft: Optional[str] = None,
        name: Optional[str] = None,
        params: Optional[Dict[str, Any]] = None,
    ) -> Dict[str, Any]:
        """Hang a filter on one item, so a camera keyed in one scene is not keyed in all of them."""
        params: Dict[str, Any] = {}
        params["item"] = item
        params["scene"] = scene
        params["type"] = type
        if draft is not None:
            params["draft"] = draft
        if name is not None:
            params["name"] = name
        if params is not None:
            params["params"] = params
        return await self._call("scene.item.filter.add", params)

    async def scene_item_filter_remove(
        self,
        filter: str,
        item: str,
        scene: str,
        *,
        draft: Optional[str] = None,
        enabled: Optional[bool] = None,
        params: Optional[Dict[str, Any]] = None,
    ) -> Dict[str, Any]:
        """Take a filter off an item."""
        params: Dict[str, Any] = {}
        params["filter"] = filter
        params["item"] = item
        params["scene"] = scene
        if draft is not None:
            params["draft"] = draft
        if enabled is not None:
            params["enabled"] = enabled
        if params is not None:
            params["params"] = params
        return await self._call("scene.item.filter.remove", params)

    async def scene_item_filter_set(
        self,
        filter: str,
        item: str,
        scene: str,
        *,
        draft: Optional[str] = None,
        enabled: Optional[bool] = None,
        params: Optional[Dict[str, Any]] = None,
    ) -> Dict[str, Any]:
        """Change one of an item's filters, or turn it off without taking it out."""
        params: Dict[str, Any] = {}
        params["filter"] = filter
        params["item"] = item
        params["scene"] = scene
        if draft is not None:
            params["draft"] = draft
        if enabled is not None:
            params["enabled"] = enabled
        if params is not None:
            params["params"] = params
        return await self._call("scene.item.filter.set", params)

    async def scene_item_fit_to_canvas(
        self,
        items: List[str],
        scene: str,
        *,
        axis: Optional[str] = None,
        cols: Optional[int] = None,
        draft: Optional[str] = None,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        edge: Optional[str] = None,
        name: Optional[str] = None,
        seq: Optional[int] = None,
        to: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Put items over the whole canvas, keeping their aspect ratio inside it."""
        params: Dict[str, Any] = {}
        params["items"] = items
        params["scene"] = scene
        if axis is not None:
            params["axis"] = axis
        if cols is not None:
            params["cols"] = cols
        if draft is not None:
            params["draft"] = draft
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if edge is not None:
            params["edge"] = edge
        if name is not None:
            params["name"] = name
        if seq is not None:
            params["seq"] = seq
        if to is not None:
            params["to"] = to
        return await self._call("scene.item.fit_to_canvas", params)

    async def scene_item_group(
        self,
        items: List[str],
        scene: str,
        *,
        axis: Optional[str] = None,
        cols: Optional[int] = None,
        draft: Optional[str] = None,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        edge: Optional[str] = None,
        name: Optional[str] = None,
        seq: Optional[int] = None,
        to: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Put items into a group. The picture does not change."""
        params: Dict[str, Any] = {}
        params["items"] = items
        params["scene"] = scene
        if axis is not None:
            params["axis"] = axis
        if cols is not None:
            params["cols"] = cols
        if draft is not None:
            params["draft"] = draft
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if edge is not None:
            params["edge"] = edge
        if name is not None:
            params["name"] = name
        if seq is not None:
            params["seq"] = seq
        if to is not None:
            params["to"] = to
        return await self._call("scene.item.group", params)

    async def scene_item_match_size(
        self,
        items: List[str],
        scene: str,
        *,
        axis: Optional[str] = None,
        cols: Optional[int] = None,
        draft: Optional[str] = None,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        edge: Optional[str] = None,
        name: Optional[str] = None,
        seq: Optional[int] = None,
        to: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Make items the same size as another one."""
        params: Dict[str, Any] = {}
        params["items"] = items
        params["scene"] = scene
        if axis is not None:
            params["axis"] = axis
        if cols is not None:
            params["cols"] = cols
        if draft is not None:
            params["draft"] = draft
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if edge is not None:
            params["edge"] = edge
        if name is not None:
            params["name"] = name
        if seq is not None:
            params["seq"] = seq
        if to is not None:
            params["to"] = to
        return await self._call("scene.item.match_size", params)

    async def scene_item_move(
        self,
        item: str,
        scene: str,
        to_scene: str,
    ) -> Dict[str, Any]:
        """Move an item to another scene, keeping its transform and filters."""
        params: Dict[str, Any] = {}
        params["item"] = item
        params["scene"] = scene
        params["to_scene"] = to_scene
        return await self._call("scene.item.move", params)

    async def scene_item_remove(
        self,
        item: str,
        scene: str,
        *,
        draft: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Take an item off a scene."""
        params: Dict[str, Any] = {}
        params["item"] = item
        params["scene"] = scene
        if draft is not None:
            params["draft"] = draft
        return await self._call("scene.item.remove", params)

    async def scene_item_reorder(
        self,
        item: str,
        scene: str,
        *,
        after: Optional[str] = None,
        before: Optional[str] = None,
        draft: Optional[str] = None,
        seq: Optional[int] = None,
    ) -> Dict[str, Any]:
        """Move an item up or down the stack, between two named neighbours."""
        params: Dict[str, Any] = {}
        params["item"] = item
        params["scene"] = scene
        if after is not None:
            params["after"] = after
        if before is not None:
            params["before"] = before
        if draft is not None:
            params["draft"] = draft
        if seq is not None:
            params["seq"] = seq
        return await self._call("scene.item.reorder", params)

    async def scene_item_schema(
        self,
        type: str,
    ) -> Dict[str, Any]:
        """What one item type takes: a graphic's OGraf schema, or a source or filter plugin's settings schema. The same JSON Schema every client renders an inspector from."""
        params: Dict[str, Any] = {}
        params["type"] = type
        return await self._call("scene.item.schema", params)

    async def scene_item_set(
        self,
        item: str,
        props: Dict[str, Any],
        scene: str,
        *,
        draft: Optional[str] = None,
        duration_ms: Optional[int] = None,
        easing: Optional[str] = None,
        seq: Optional[int] = None,
    ) -> Dict[str, Any]:
        """Assign an item's properties. Only the keys named move; the rest are left alone, so calling it twice with the same body changes nothing the second time."""
        params: Dict[str, Any] = {}
        params["item"] = item
        params["props"] = props
        params["scene"] = scene
        if draft is not None:
            params["draft"] = draft
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if easing is not None:
            params["easing"] = easing
        if seq is not None:
            params["seq"] = seq
        return await self._call("scene.item.set", params)

    async def scene_item_ungroup(
        self,
        item: str,
        scene: str,
        *,
        draft: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Take a group apart, leaving every child exactly where it looked."""
        params: Dict[str, Any] = {}
        params["item"] = item
        params["scene"] = scene
        if draft is not None:
            params["draft"] = draft
        return await self._call("scene.item.ungroup", params)

    async def scene_layout_copy(
        self,
        scene: str,
    ) -> Layout:
        """Read one scene's geometry, to paste onto another."""
        params: Dict[str, Any] = {}
        params["scene"] = scene
        return await self._call("scene.layout.copy", params)

    async def scene_layout_list(
        self,
    ) -> LayoutListing:
        """The layouts that ship with the core, with the parameters each one takes."""
        params: Dict[str, Any] = {}
        return await self._call("scene.layout.list", params)

    async def scene_layout_paste(
        self,
        scene: str,
        *,
        layout: Any = None,
        match: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Put one scene's geometry onto another's items, matched by name first and slot order second. Items that match nothing are left alone."""
        params: Dict[str, Any] = {}
        params["scene"] = scene
        if layout is not None:
            params["layout"] = layout
        if match is not None:
            params["match"] = match
        return await self._call("scene.layout.paste", params)

    async def scene_list(
        self,
    ) -> SceneListing:
        """Every scene in the collection, with how many items it has, the sources it draws and whether it is armed."""
        params: Dict[str, Any] = {}
        return await self._call("scene.list", params)

    async def scene_params_get(
        self,
    ) -> Dict[str, Any]:
        """The collection's typed parameters, readable without their values, so a client discovers what is fillable before filling it."""
        params: Dict[str, Any] = {}
        return await self._call("scene.params.get", params)

    async def scene_params_set(
        self,
        *,
        scene: Optional[str] = None,
        values: Optional[Dict[str, Any]] = None,
    ) -> Dict[str, Any]:
        """Set the collection's parameter values, declaring any that are new. A `{{name}}` in any string property of any item follows them, so one call changes every lower third that uses it."""
        params: Dict[str, Any] = {}
        if scene is not None:
            params["scene"] = scene
        if values is not None:
            params["values"] = values
        return await self._call("scene.params.set", params)

    async def scene_preview_frame(
        self,
        *,
        width: Optional[int] = None,
    ) -> Dict[str, Any]:
        """A still of the armed scene as base64 JPEG, the floor every client has."""
        params: Dict[str, Any] = {}
        if width is not None:
            params["width"] = width
        return await self._call("scene.preview.frame", params)

    async def scene_preview_set(
        self,
        *,
        after_take: Optional[Union[AfterTake, None]] = None,
        draft: Optional[str] = None,
        scene: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Arm a scene. The armed scene is the preview, and program.take with no argument takes it. after_take sets what is armed after a take, for every client."""
        params: Dict[str, Any] = {}
        if after_take is not None:
            params["after_take"] = after_take
        if draft is not None:
            params["draft"] = draft
        if scene is not None:
            params["scene"] = scene
        return await self._call("scene.preview.set", params)

    async def scene_redo(
        self,
        *,
        force: Optional[bool] = None,
    ) -> HistoryStep:
        """Put back what your undo took away."""
        params: Dict[str, Any] = {}
        if force is not None:
            params["force"] = force
        return await self._call("scene.redo", params)

    async def scene_remove(
        self,
        scene: str,
    ) -> SceneRemoved:
        """Delete a scene. What is on air is not touched."""
        params: Dict[str, Any] = {}
        params["scene"] = scene
        return await self._call("scene.remove", params)

    async def scene_rename(
        self,
        scene: str,
        *,
        color: Optional[str] = None,
        name: Optional[str] = None,
    ) -> SceneView:
        """Change a scene's name, its colour, or both. Names and colours live on the document, so every client, the tally and an agent see the same ones."""
        params: Dict[str, Any] = {}
        params["scene"] = scene
        if color is not None:
            params["color"] = color
        if name is not None:
            params["name"] = name
        return await self._call("scene.rename", params)

    async def scene_transaction_abort(
        self,
    ) -> Dict[str, Any]:
        """Throw your batch away. What you changed in it goes back to where it was, except where somebody else has changed it since."""
        params: Dict[str, Any] = {}
        return await self._call("scene.transaction.abort", params)

    async def scene_transaction_begin(
        self,
    ) -> Dict[str, Any]:
        """Start a batch. Everything you do until the commit applies on one frame or not at all, and undoes in one step. Other clients' edits go on meanwhile."""
        params: Dict[str, Any] = {}
        return await self._call("scene.transaction.begin", params)

    async def scene_transaction_commit(
        self,
    ) -> Dict[str, Any]:
        """Apply the batch."""
        params: Dict[str, Any] = {}
        return await self._call("scene.transaction.commit", params)

    async def scene_undo(
        self,
        *,
        force: Optional[bool] = None,
    ) -> HistoryStep:
        """Undo your last change. Each client has its own stack, so this never takes back somebody else's. A drag marked with scene.history.mark undoes as one step."""
        params: Dict[str, Any] = {}
        if force is not None:
            params["force"] = force
        return await self._call("scene.undo", params)

    async def scene_validate(
        self,
        *,
        scene: Optional[str] = None,
    ) -> Validation:
        """Overlaps, items off the canvas, safe area breaches and missing sources: what to fix before saying a scene is done."""
        params: Dict[str, Any] = {}
        if scene is not None:
            params["scene"] = scene
        return await self._call("scene.validate", params)

    async def setup_get(
        self,
        piece: str,
    ) -> SetupStatus:
        """Where one piece stands, without starting anything."""
        params: Dict[str, Any] = {}
        params["piece"] = piece
        return await self._call("setup.get", params)

    async def setup_list(
        self,
    ) -> List[SetupStatus]:
        """Where each piece the mixer sets up on first use stands: the browser renderer (`web`) and every first party plugin this copy carries."""
        params: Dict[str, Any] = {}
        return await self._call("setup.list", params)

    async def setup_start(
        self,
        piece: str,
    ) -> SetupStatus:
        """Set a piece up now, or join the set up already running, and answer at once with where it stands. Progress follows as `event/setup.changed`. Sources waiting on the piece start by themselves when it is ready."""
        params: Dict[str, Any] = {}
        params["piece"] = piece
        return await self._call("setup.start", params)

    async def sfx_import(
        self,
        path: str,
        *,
        bus: Optional[str] = None,
        gain_db: Optional[float] = None,
        hotkey: Optional[str] = None,
        label: Optional[str] = None,
        name: Optional[str] = None,
    ) -> SfxPadReply:
        """Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file."""
        params: Dict[str, Any] = {}
        params["path"] = path
        if bus is not None:
            params["bus"] = bus
        if gain_db is not None:
            params["gain_db"] = gain_db
        if hotkey is not None:
            params["hotkey"] = hotkey
        if label is not None:
            params["label"] = label
        if name is not None:
            params["name"] = name
        return await self._call("sfx.import", params)

    async def sfx_list(
        self,
    ) -> SfxList:
        """Every sound pad, with its label, gain, bus and key, and the plays sounding now."""
        params: Dict[str, Any] = {}
        return await self._call("sfx.list", params)

    async def sfx_play(
        self,
        name: str,
        *,
        bus: Optional[str] = None,
        gain_db: Optional[float] = None,
    ) -> SfxPlaying:
        """Fire a pad once into the programme mix, or its bus. Several can sound at once."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if bus is not None:
            params["bus"] = bus
        if gain_db is not None:
            params["gain_db"] = gain_db
        return await self._call("sfx.play", params)

    async def sfx_remove(
        self,
        name: str,
    ) -> SfxPadReply:
        """Delete a pad and its file, stopping any play of it first."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("sfx.remove", params)

    async def sfx_set(
        self,
        name: str,
        *,
        bus: Optional[str] = None,
        gain_db: Optional[float] = None,
        hotkey: Optional[str] = None,
        label: Optional[str] = None,
    ) -> SfxPadReply:
        """Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if bus is not None:
            params["bus"] = bus
        if gain_db is not None:
            params["gain_db"] = gain_db
        if hotkey is not None:
            params["hotkey"] = hotkey
        if label is not None:
            params["label"] = label
        return await self._call("sfx.set", params)

    async def sfx_stop(
        self,
        *,
        id: Optional[str] = None,
        name: Optional[str] = None,
    ) -> SfxStopped:
        """Stop one play by id, every play of a pad by name, or with neither every pad sounding."""
        params: Dict[str, Any] = {}
        if id is not None:
            params["id"] = id
        if name is not None:
            params["name"] = name
        return await self._call("sfx.stop", params)

    async def show_add(
        self,
        name: str,
        *,
        compositing: Optional[bool] = None,
        from_: Optional[Union[ShowFrom, None]] = None,
        input: Optional[Union[InputSpec, None]] = None,
        outputs: Optional[List[ShowOutputSpec]] = None,
    ) -> Show:
        """Make another show and start it: empty, a copy of a show (without its outputs, so nothing goes out twice), or from a project file."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if compositing is not None:
            params["compositing"] = compositing
        if from_ is not None:
            params["from"] = from_
        if input is not None:
            params["input"] = input
        if outputs is not None:
            params["outputs"] = outputs
        return await self._call("show.add", params)

    async def show_add_many(
        self,
        shows: List[ShowAdd],
        *,
        dry_run: Optional[bool] = None,
    ) -> ShowAddManyResult:
        """Make many shows in one call, such as every channel of a headend. The whole batch is checked first. With dry_run (the default) nothing is made: the answer says what would be, what its renditions would cost and whether the governor would admit them. Without it, every show that fits is made and the rest are refused with why; a show is made whole or not at all."""
        params: Dict[str, Any] = {}
        params["shows"] = shows
        if dry_run is not None:
            params["dry_run"] = dry_run
        return await self._call("show.add_many", params)

    async def show_close(
        self,
        id: str,
        *,
        keep_running: Optional[bool] = None,
    ) -> Show:
        """Close a show from the page's tab row, as quitting closes the app: nothing of it is deleted. It stops, and stays stopped across a restart of the station, unless keep_running, when it carries on in the background. Refused for the last open show. show.open brings it back."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if keep_running is not None:
            params["keep_running"] = keep_running
        return await self._call("show.close", params)

    async def show_list(
        self,
    ) -> ShowList:
        """Every show on this machine: its name, whether it is running, what is on air, what its outputs send and what its process costs. `current` is the show a client reaches when it names none."""
        params: Dict[str, Any] = {}
        return await self._call("show.list", params)

    async def show_open(
        self,
        id: str,
    ) -> Show:
        """Put a closed show back in the tab row. One that closing stopped starts again."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("show.open", params)

    async def show_output_add(
        self,
        id: str,
        *,
        enabled: Optional[bool] = None,
        key: Optional[str] = None,
        label: Optional[str] = None,
        output: Optional[str] = None,
        params: Optional[HlsOutputParams] = None,
        platform: Optional[str] = None,
        rendition: Optional[Union[RenditionChoice, None]] = None,
        uri: Optional[str] = None,
    ) -> Show:
        """Send a show without compositing to another place: an address (SRT, RTMP, UDP, RTP or RIST), a platform and its key, or hls://<name> to serve it as HLS from this port. Left without a rendition it copies the input's bytes; with one it is planned and admitted by the governor. The key is write only."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if enabled is not None:
            params["enabled"] = enabled
        if key is not None:
            params["key"] = key
        if label is not None:
            params["label"] = label
        if output is not None:
            params["output"] = output
        if params is not None:
            params["params"] = params
        if platform is not None:
            params["platform"] = platform
        if rendition is not None:
            params["rendition"] = rendition
        if uri is not None:
            params["uri"] = uri
        return await self._call("show.output.add", params)

    async def show_output_remove(
        self,
        id: str,
        output: str,
    ) -> Show:
        """Stop one output of a show without compositing and forget it, key and all."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["output"] = output
        return await self._call("show.output.remove", params)

    async def show_output_set(
        self,
        id: str,
        output: str,
        *,
        enabled: Optional[bool] = None,
        key: Optional[str] = None,
        label: Optional[str] = None,
        params: Optional[HlsOutputParams] = None,
        rendition: Optional[Union[RenditionChoice, None]] = None,
        uri: Optional[str] = None,
    ) -> Show:
        """Change one output of a show without compositing, naming only what moves: another address, a new key, on or off, copy or a rendition."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["output"] = output
        if enabled is not None:
            params["enabled"] = enabled
        if key is not None:
            params["key"] = key
        if label is not None:
            params["label"] = label
        if params is not None:
            params["params"] = params
        if rendition is not None:
            params["rendition"] = rendition
        if uri is not None:
            params["uri"] = uri
        return await self._call("show.output.set", params)

    async def show_remove(
        self,
        id: str,
    ) -> ShowRemoved:
        """Stop a show and remove it with its folder. Refused for the last show and for main, the show the station was started with."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("show.remove", params)

    async def show_remove_many(
        self,
        ids: List[str],
    ) -> ShowRemoveManyResult:
        """Stop and remove many shows. Each id that cannot go (main, or one not there) is refused with why, and the rest go."""
        params: Dict[str, Any] = {}
        params["ids"] = ids
        return await self._call("show.remove_many", params)

    async def show_rename(
        self,
        id: str,
        name: str,
    ) -> Show:
        """Give a show another name. Its id stays."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["name"] = name
        return await self._call("show.rename", params)

    async def show_set(
        self,
        id: str,
        *,
        alarms: Optional[Union[AlarmSettings, None]] = None,
        compositing: Optional[bool] = None,
        input: Optional[Union[InputSpec, None]] = None,
        name: Optional[str] = None,
    ) -> ShowSetResult:
        """Change a show's name, its input, or whether it composites. Turning compositing on starts a show process whose one source is the input and moves the outputs to it; turning it off hands them back to the direct host, when the show has one source and no scenes in use. A switch can take half a minute, so it answers at once with a task_id and the show as it is; task.get with that id carries this answer, with how long the outputs were off, once it is done."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if alarms is not None:
            params["alarms"] = alarms
        if compositing is not None:
            params["compositing"] = compositing
        if input is not None:
            params["input"] = input
        if name is not None:
            params["name"] = name
        return await self._call("show.set", params)

    async def show_start(
        self,
        id: str,
    ) -> Show:
        """Start a stopped or failed show."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("show.start", params)

    async def show_stats(
        self,
        *,
        fields: Optional[List[str]] = None,
        ids: Optional[List[str]] = None,
    ) -> ShowStatsList:
        """Health, input numbers and each output's numbers for many shows in one read, from what the station already holds, so it is cheap to call every second for two hundred shows. `fields` narrows it to health, input or outputs."""
        params: Dict[str, Any] = {}
        if fields is not None:
            params["fields"] = fields
        if ids is not None:
            params["ids"] = ids
        return await self._call("show.stats", params)

    async def show_stop(
        self,
        id: str,
    ) -> Show:
        """Stop a show. It keeps its config, and stays stopped when the station starts again, until show.start."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("show.stop", params)

    async def snapshot_get(
        self,
        id: str,
        *,
        allow_large: Optional[bool] = None,
        force: Optional[bool] = None,
        width: Optional[int] = None,
    ) -> Dict[str, Any]:
        """One JPEG: the whole contact sheet, the programme, or one source cut out of the mosaic."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if allow_large is not None:
            params["allow_large"] = allow_large
        if force is not None:
            params["force"] = force
        if width is not None:
            params["width"] = width
        return await self._call("snapshot.get", params)

    async def source_add(
        self,
        uri: str,
        *,
        id: Optional[str] = None,
        kind: Optional[str] = None,
        name: Optional[str] = None,
        superimpose: Optional[str] = None,
        **extra: Any,
    ) -> SourceStatus:
        """Add a source while the mixer runs. Answers with the id it got and the whole source record."""
        params: Dict[str, Any] = {}
        params["uri"] = uri
        if id is not None:
            params["id"] = id
        if kind is not None:
            params["kind"] = kind
        if name is not None:
            params["name"] = name
        if superimpose is not None:
            params["superimpose"] = superimpose
        params.update(extra)
        return await self._call("source.add", params)

    async def source_audio_set(
        self,
        id: str,
        *,
        gain: Optional[float] = None,
        media: Optional[List[Optional[float]]] = None,
        muted: Optional[bool] = None,
        page: Optional[float] = None,
    ) -> SourceAudioState:
        """Move a source's audio: the fader, the mute, and for a superimposed page the balance between its own sound and the videos under it."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if gain is not None:
            params["gain"] = gain
        if media is not None:
            params["media"] = media
        if muted is not None:
            params["muted"] = muted
        if page is not None:
            params["page"] = page
        return await self._call("source.audio.set", params)

    async def source_backup_return(
        self,
        id: str,
    ) -> SourceStatus:
        """Go back from the backup to the source now, over the rule's transition. Refused while the source has no picture."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("source.backup.return", params)

    async def source_backup_stay(
        self,
        id: str,
    ) -> SourceStatus:
        """Keep the backup on even once the source is back, until source.backup.return."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("source.backup.stay", params)

    async def source_duplicate(
        self,
        id: str,
        *,
        name: Optional[str] = None,
        new_id: Optional[str] = None,
    ) -> SourceStatus:
        """Add another source like one the mixer has: the same address and settings under a new id. A client cannot do this with source.add, because the address it is shown has everything after the host cut off."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if name is not None:
            params["name"] = name
        if new_id is not None:
            params["new_id"] = new_id
        return await self._call("source.duplicate", params)

    async def source_get(
        self,
        id: str,
    ) -> SourceStatus:
        """One source. Refused with the ids that exist when there is no such source."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("source.get", params)

    async def source_group(
        self,
        sources: List[str],
        *,
        name: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Put sources in a tray folder. A tag for finding things, not a group on the canvas."""
        params: Dict[str, Any] = {}
        params["sources"] = sources
        if name is not None:
            params["name"] = name
        return await self._call("source.group", params)

    async def source_key_color(
        self,
        id: str,
        *,
        screen: Optional[str] = None,
        x: Optional[float] = None,
        y: Optional[float] = None,
    ) -> KeyColor:
        """The colour to key a source on: the colour at a point of its picture, or with no point the green or blue screen it stands in front of."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if screen is not None:
            params["screen"] = screen
        if x is not None:
            params["x"] = x
        if y is not None:
            params["y"] = y
        return await self._call("source.key_color", params)

    async def source_list(
        self,
    ) -> List[SourceStatus]:
        """Every source, with its state, whether it has video and audio, and its fader."""
        params: Dict[str, Any] = {}
        return await self._call("source.list", params)

    async def source_missing(
        self,
        *,
        ids: Optional[List[str]] = None,
    ) -> List[MissingSource]:
        """Sources that are not running, and why: failed, could not be started (with the error and the action that fixes it), removed, or unknown. Pass the ids a scene draws, or none for every one the mixer knows about."""
        params: Dict[str, Any] = {}
        if ids is not None:
            params["ids"] = ids
        return await self._call("source.missing", params)

    async def source_on_loss_clear(
        self,
        id: str,
    ) -> SourceStatus:
        """Take a source's backup away. If the backup is on now, the source is drawn as itself again at once."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("source.on_loss.clear", params)

    async def source_on_loss_set(
        self,
        id: str,
        *,
        after_secs: Optional[float] = None,
        backup: Optional[str] = None,
        duration_ms: Optional[int] = None,
        return_: Optional[Union[ReturnMode, None]] = None,
        return_after_secs: Optional[float] = None,
        transition: Optional[str] = None,
    ) -> SourceStatus:
        """Give a source a backup: another source drawn in its place, wherever it appears, once it has had no picture for after_secs, and taken off again when it is back. Only the fields named change; a source with no backup yet needs `backup`."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if after_secs is not None:
            params["after_secs"] = after_secs
        if backup is not None:
            params["backup"] = backup
        if duration_ms is not None:
            params["duration_ms"] = duration_ms
        if return_ is not None:
            params["return"] = return_
        if return_after_secs is not None:
            params["return_after_secs"] = return_after_secs
        if transition is not None:
            params["transition"] = transition
        return await self._call("source.on_loss.set", params)

    async def source_page_input(
        self,
        events: List[PageEvent],
        id: str,
    ) -> PageInputResult:
        """Click, scroll and type into a web page source, as a person would in a browser. Points are shares of the page from 0.0 to 1.0. Nothing waits on the page: events the renderer cannot keep up with are dropped and counted."""
        params: Dict[str, Any] = {}
        params["events"] = events
        params["id"] = id
        return await self._call("source.page.input", params)

    async def source_page_navigate(
        self,
        id: str,
        *,
        action: Optional[PageAction] = None,
        url: Optional[str] = None,
    ) -> PageNavigateResult:
        """Take a web page source to another address, or back, forward or reload. A new address is kept as the source's own, so a saved project opens it there."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if action is not None:
            params["action"] = action
        if url is not None:
            params["url"] = url
        return await self._call("source.page.navigate", params)

    async def source_remove(
        self,
        id: str,
    ) -> Dict[str, Any]:
        """Remove a source. If it is on programme the mixer cuts to the slate first."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("source.remove", params)

    async def source_restart(
        self,
        id: str,
    ) -> SourceStatus:
        """Build a source's pipeline again now, rather than waiting for its next retry. For a source that could not be started or was removed, use source.restore."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("source.restart", params)

    async def source_restore(
        self,
        id: str,
    ) -> SourceStatus:
        """Put back a source that source.remove took away, as it was: same id, address, settings, fader and mute. The mixer remembers the last sixteen it removed, until it restarts."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("source.restore", params)

    async def source_seek(
        self,
        id: str,
        position_ms: float,
    ) -> SourcePositionState:
        """Move a seekable source to a position. Answers with where it actually landed."""
        params: Dict[str, Any] = {}
        params["id"] = id
        params["position_ms"] = position_ms
        return await self._call("source.seek", params)

    async def source_set(
        self,
        id: str,
        *,
        color: Optional[str] = None,
        latency_ms: Optional[int] = None,
        name: Optional[str] = None,
        params: Optional[Dict[str, Any]] = None,
        place: Optional[Union[Place, None]] = None,
        transport: Optional[Union[BridgeTransport, None]] = None,
    ) -> SourceStatus:
        """Change a running source: its name and colour, its params, or where it runs. The name and colour live on the scene document. Moving a source between the core, a sidecar and a node is `place`; the programme keeps its frame rate across the move and the compositor covers the swap."""
        params: Dict[str, Any] = {}
        params["id"] = id
        if color is not None:
            params["color"] = color
        if latency_ms is not None:
            params["latency_ms"] = latency_ms
        if name is not None:
            params["name"] = name
        if params is not None:
            params["params"] = params
        if place is not None:
            params["place"] = place
        if transport is not None:
            params["transport"] = transport
        return await self._call("source.set", params)

    async def task_cancel(
        self,
        task_id: str,
    ) -> Dict[str, Any]:
        """Ask a piece of long running work to stop. Cooperative: the answer says the request landed, not that the work has stopped yet."""
        params: Dict[str, Any] = {}
        params["task_id"] = task_id
        return await self._call("task.cancel", params)

    async def task_get(
        self,
        task_id: str,
    ) -> TaskView:
        """How a piece of long running work is getting on, and its answer once it has one."""
        params: Dict[str, Any] = {}
        params["task_id"] = task_id
        return await self._call("task.get", params)

    async def task_list(
        self,
    ) -> List[TaskView]:
        """Every background job this core knows about, newest first."""
        params: Dict[str, Any] = {}
        return await self._call("task.list", params)

    async def template_check(
        self,
        *,
        html: Optional[str] = None,
        name: Optional[str] = None,
        svg: Optional[str] = None,
    ) -> TemplateChecked:
        """Read an SVG or HTML template the way saving or drawing it would, and say what to fix. Writes nothing."""
        params: Dict[str, Any] = {}
        if html is not None:
            params["html"] = html
        if name is not None:
            params["name"] = name
        if svg is not None:
            params["svg"] = svg
        return await self._call("template.check", params)

    async def template_fields(
        self,
        id: str,
    ) -> TemplateFields:
        """A running graphic's fields: each one's label, type, default and what it shows now."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("template.fields", params)

    async def template_get(
        self,
        name: str,
    ) -> TemplateDoc:
        """One template, with its SVG or HTML as written."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("template.get", params)

    async def template_list(
        self,
    ) -> TemplateList:
        """The graphic templates: the built in packs and the SVG and HTML templates in the media library, each with its fields."""
        params: Dict[str, Any] = {}
        return await self._call("template.list", params)

    async def template_save(
        self,
        name: str,
        *,
        html: Optional[str] = None,
        replace: Optional[bool] = None,
        svg: Optional[str] = None,
    ) -> TemplateSaved:
        """Check an SVG or HTML template and write it into the media library."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if html is not None:
            params["html"] = html
        if replace is not None:
            params["replace"] = replace
        if svg is not None:
            params["svg"] = svg
        return await self._call("template.save", params)

    async def token_create(
        self,
        *,
        id: Optional[str] = None,
        label: Optional[str] = None,
        scope: Optional[Scope] = None,
    ) -> TokenCreated:
        """Make a token for one phone or tablet, with the read, operate (the default) or admin scope. The secret is in this answer and nowhere else: the mixer keeps only a digest of it. Open the page at https://<host>:<port>/#token=<token> to sign the device in."""
        params: Dict[str, Any] = {}
        if id is not None:
            params["id"] = id
        if label is not None:
            params["label"] = label
        if scope is not None:
            params["scope"] = scope
        return await self._call("token.create", params)

    async def token_list(
        self,
    ) -> TokenList:
        """Every device token: its id, label, scope and when it was made. Never a secret."""
        params: Dict[str, Any] = {}
        return await self._call("token.list", params)

    async def token_revoke(
        self,
        id: str,
    ) -> TokenRevoked:
        """Take a device token back. The device's next call is refused, including on a connection it already has open."""
        params: Dict[str, Any] = {}
        params["id"] = id
        return await self._call("token.revoke", params)

    async def tool_call(
        self,
        name: str,
        *,
        arguments: Any = None,
        source: Optional[str] = None,
    ) -> Dict[str, Any]:
        """Call one of a plugin's tools, in MCP's shape. The name is `<plugin>/<tool>`, or the bare tool name when only one plugin has it."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if arguments is not None:
            params["arguments"] = arguments
        if source is not None:
            params["source"] = source
        return await self._call("tool.call", params)

    async def ui_style_get(
        self,
    ) -> UiStyle:
        """The operator's own stylesheet for the web UI, applied after the theme on every page of this install. Empty when there is none."""
        params: Dict[str, Any] = {}
        return await self._call("ui.style.get", params)

    async def ui_style_set(
        self,
        css: str,
    ) -> UiStyle:
        """Keep a stylesheet for the web UI, applied after the chosen theme on every page of this install: override the theme's custom properties (--accent, --bg and the rest) or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was."""
        params: Dict[str, Any] = {}
        params["css"] = css
        return await self._call("ui.style.set", params)

    async def user_add(
        self,
        name: str,
        password: str,
        *,
        confirm: Optional[ConfirmPolicy] = None,
        role: Optional[Role] = None,
    ) -> UserChanged:
        """Make an account with a username, a role (view, operate or admin) and a password of at least 8 characters. The first account must be an admin, and once one exists the page asks everybody for a username and password instead of a token."""
        params: Dict[str, Any] = {}
        params["name"] = name
        params["password"] = password
        if confirm is not None:
            params["confirm"] = confirm
        if role is not None:
            params["role"] = role
        return await self._call("user.add", params)

    async def user_list(
        self,
    ) -> UserList:
        """Every account: its name, role, whether it is disabled, and how many sessions it has signed in. Never a password."""
        params: Dict[str, Any] = {}
        return await self._call("user.list", params)

    async def user_remove(
        self,
        name: str,
    ) -> UserChanged:
        """Remove an account and end every session it has at once. The last admin cannot be removed while other accounts remain."""
        params: Dict[str, Any] = {}
        params["name"] = name
        return await self._call("user.remove", params)

    async def user_reset_password(
        self,
        name: str,
        password: str,
    ) -> UserChanged:
        """Give an account a new password, for somebody who forgot theirs. Every session it has ends, so whoever knew the old password is signed out."""
        params: Dict[str, Any] = {}
        params["name"] = name
        params["password"] = password
        return await self._call("user.reset_password", params)

    async def user_sessions(
        self,
        *,
        name: Optional[str] = None,
    ) -> SessionList:
        """The signed in browsers, everybody's or one account's: when each signed in, from which address and browser, when it expires and when it was last seen."""
        params: Dict[str, Any] = {}
        if name is not None:
            params["name"] = name
        return await self._call("user.sessions", params)

    async def user_sign_out(
        self,
        *,
        name: Optional[str] = None,
        session: Optional[str] = None,
    ) -> SignedOut:
        """End sessions: one by its id, every session of one account by its name, or with neither every session of everybody. Each browser it ends is asked to sign in again on its next call."""
        params: Dict[str, Any] = {}
        if name is not None:
            params["name"] = name
        if session is not None:
            params["session"] = session
        return await self._call("user.sign_out", params)

    async def user_update(
        self,
        name: str,
        *,
        confirm: Optional[Union[ConfirmPolicy, None]] = None,
        disabled: Optional[bool] = None,
        role: Optional[Union[Role, None]] = None,
    ) -> UserChanged:
        """Change an account's role, confirm policy, or whether it is disabled. Disabling ends every session it has at once. The last admin cannot be disabled or given a lower role."""
        params: Dict[str, Any] = {}
        params["name"] = name
        if confirm is not None:
            params["confirm"] = confirm
        if disabled is not None:
            params["disabled"] = disabled
        if role is not None:
            params["role"] = role
        return await self._call("user.update", params)

    async def vitals_get(
        self,
    ) -> Dict[str, Any]:
        """This show's health (its state and alarms, null in the first second) and the thresholds they are judged by."""
        params: Dict[str, Any] = {}
        return await self._call("vitals.get", params)

    async def vitals_set(
        self,
        *,
        alarms: Optional[bool] = None,
        black_luma: Optional[int] = None,
        black_ratio: Optional[float] = None,
        black_secs: Optional[float] = None,
        cc_errors: Optional[int] = None,
        freeze_diff: Optional[float] = None,
        freeze_secs: Optional[float] = None,
        loss: Optional[int] = None,
        silence_db: Optional[float] = None,
        silence_secs: Optional[float] = None,
        stall_secs: Optional[float] = None,
        window_secs: Optional[float] = None,
    ) -> Dict[str, Any]:
        """Change the alarm thresholds, or whether a mosaic is kept up for the black and freeze checks while nobody is looking. Fields left out keep their defaults; a duration of 0 switches that check off. Applies within a second."""
        params: Dict[str, Any] = {}
        if alarms is not None:
            params["alarms"] = alarms
        if black_luma is not None:
            params["black_luma"] = black_luma
        if black_ratio is not None:
            params["black_ratio"] = black_ratio
        if black_secs is not None:
            params["black_secs"] = black_secs
        if cc_errors is not None:
            params["cc_errors"] = cc_errors
        if freeze_diff is not None:
            params["freeze_diff"] = freeze_diff
        if freeze_secs is not None:
            params["freeze_secs"] = freeze_secs
        if loss is not None:
            params["loss"] = loss
        if silence_db is not None:
            params["silence_db"] = silence_db
        if silence_secs is not None:
            params["silence_secs"] = silence_secs
        if stall_secs is not None:
            params["stall_secs"] = stall_secs
        if window_secs is not None:
            params["window_secs"] = window_secs
        return await self._call("vitals.set", params)
