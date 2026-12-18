// Generated from protocol.json by clients/gen/generate.py. Do not edit.
//
// Every type, method and event the core describes in `core.api`, as TypeScript.
// A method added to the core reaches this file by running:
//
//     python3 clients/gen/generate.py
//
// The drift test in test/generated.test.ts fails if this file and protocol.json
// have parted company.
/* eslint-disable */

export const API_LEVEL = 1;
export const API_COMPATIBLE = 1;

/** `account.get`: who this call is, in a person's terms. */
export interface AccountInfo {
  accounts: boolean;
  role?: Role | null;
  user?: string | null;
  via: string;
}

/** `account.change_password`. */
export interface AccountPasswordRequest {
  current: string;
  password: string;
}

/** What a write does to a file. */
export type Action = "create" | "merge" | "update" | "unchanged";

/** What pressing the button does. */
export type ActionKind = "set-config" | "install-plugin" | "enable-plugin" | "open" | "retry" | "restart" | "setup" | "copy";

/** `adbreak.start`. */
export interface AdBreakRequest {
  at_running_time_ms?: number | null;
  return_to?: string | null;
  uri: string;
}

/** An ad break, either armed for a future cue or currently on air. */
export interface AdStatus {
  on_air: boolean;
  return_to?: string | null;
  uri: string;
}

/** `channel.destination.add`. Send a channel's stream on to a platform. */
export interface AddDestinationRequest {
  enabled?: boolean | null;
  id: string;
  key?: string | null;
  label?: string | null;
  platform: string;
  rendition?: RenditionChoice | null;
  server?: string | null;
  stream?: string | null;
}

/** `filter.add`. */
export interface AddFilterRequest {
  id: string;
  params?: Record<string, unknown>;
  programme?: boolean;
  side?: string;
  source?: string | null;
  type: string;
}

/** `scene.item.filter.add`. */
export interface AddItemFilterRequest {
  draft?: string | null;
  item: string;
  name?: string | null;
  params?: Record<string, unknown>;
  scene: string;
  type: string;
}

/** `scene.item.add`. */
export interface AddItemRequest {
  content: unknown;
  draft?: string | null;
  enter?: unknown;
  exit?: unknown;
  name?: string | null;
  scene: string;
  transform?: unknown;
  visible?: boolean | null;
}

/**
 * `output.add`. The id and the URL are the whole of it for an RTMP
 * destination; anything else a kind understands rides in `params`.
 */
export interface AddOutputRequest {
  id: string;
  policy?: string | null;
  rendition?: Record<string, unknown> | null;
  uri?: string;
  [key: string]: unknown;
}

/** `plugin.add`. */
export interface AddPluginRequest {
  source: string;
}

export interface AddSceneRequest {
  color?: string | null;
  name: string;
}

/** `source.add`. */
export interface AddSourceRequest {
  id?: string | null;
  kind?: string | null;
  name?: string | null;
  superimpose?: string | null;
  uri: string;
  [key: string]: unknown;
}

/** What Preview holds after a Take. See the module. */
export type AfterTake = "same" | "swap";

/** `ext.agent`. `true` takes the default thresholds; an object moves them. */
export type AgentExt = boolean | {
  black?: number | null;
  freeze_ms?: number | null;
  shot?: number | null;
  silence_ms?: number | null;
};

export interface AgentStateRequest {
  response_format?: ResponseFormat;
}

/** The agent tools this mixer knows how to set up. */
export type AgentTool = "claude" | "opencode" | "pi" | "codex" | "gemini" | "cursor" | "vscode" | "other";

/** One condition that holds now. */
export interface Alarm {
  detail: string;
  kind: AlarmKind;
  since_ms: number;
}

/** What an alarm is about. */
export type AlarmKind = "no-input" | "stall" | "black" | "freeze" | "silence" | "cc-errors" | "loss" | "output-failed" | "governor-refused" | "shed" | "memory";

/**
 * A show's alarms, as a person sets them from the page. Left out fields
 * keep the measuring side's defaults; a duration of 0 switches that check
 * off.
 */
export interface AlarmSettings {
  black_ms?: number | null;
  enabled?: boolean | null;
  freeze_ms?: number | null;
  silence_dbfs?: number | null;
  silence_ms?: number | null;
}

/** The nine alignment keywords, used to place content inside its frame. */
export type Align = "top-left" | "top-center" | "top-right" | "center-left" | "center" | "center-right" | "bottom-left" | "bottom-center" | "bottom-right";

/** One angle's ring, as it stands. */
export interface AngleStatus {
  bytes: number;
  dropped: number;
  encoder: string;
  gops: number;
  held_secs: number;
  id: string;
  waiting?: string | null;
}

/** When a change to a key takes effect. */
export type Applies = "live" | "next_source" | "restart";

/** `scene.edit.apply`. */
export interface ApplyDraftRequest {
  draft: string;
  force?: boolean;
}

/** `scene.apply_graphic`. */
export interface ApplyGraphicRequest {
  frame?: boolean;
  graphic: string;
  item?: string | null;
  play?: boolean;
  stop?: boolean;
  values?: Record<string, unknown>;
}

/** `scene.apply_layout`. */
export interface ApplyLayoutRequest {
  duration_ms?: number | null;
  easing?: string | null;
  layout: string;
  name?: string | null;
  scene?: string | null;
  values?: Record<string, unknown>;
}

export interface ApplyRequest {
  dry_run?: boolean;
  force?: boolean;
  keep_sources?: boolean;
  name: string;
}

/** What `preset.apply` answers with. */
export interface ApplyResult {
  applied?: unknown;
  dry_run: boolean;
  live: string[];
  needs_restart: string[];
  plan: unknown;
}

/** A file the collection carries with it. */
export interface Asset {
  path: string;
  sha256?: string | null;
  size?: number | null;
}

/**
 * Whether the item's source is heard. A source is audible when any live item
 * of it says so, which is OBS's behaviour and changes no pad topology.
 */
export type Audio = "follow" | "always" | "never";

export type AudioCodec = "aac" | "opus" | "mp3" | "ac3" | "pcm" | "other";

/** One sound card a bus can be played on. */
export interface AudioDevice {
  api?: string | null;
  id: string;
  index: number;
  name: string;
}

/** `audio.device.list`. */
export interface AudioDeviceList {
  devices: AudioDevice[];
}

/**
 * `source.audio.set` takes an id as well as the levels: the id comes off the
 * path on REST and out of the params on `/rpc`, and both land in one object.
 */
export interface AudioSetParams {
  gain?: number | null;
  id: string;
  media?: Array<number | null>;
  muted?: boolean | null;
  page?: number | null;
}

/** A sound as it is. */
export interface AudioShape {
  bitrate_kbps: number;
  channels: number;
  codec: AudioCodec;
  sample_rate: number;
}

/** The audio desk as `audio.bus.list` and the status snapshot report it. */
export interface AudioStatus {
  buses: BusStatus[];
  cue?: string[];
  master: MasterConfig;
}

/** The audio an output wants. Every field left out is taken from the source. */
export interface AudioWant {
  bitrate_kbps?: number | null;
  channels?: number | null;
  codec?: AudioCodec | null;
  sample_rate?: number | null;
  tracks?: Tracks | null;
}

export interface BackendInfo {
  audio_decoder: string;
  audio_encoder: string;
  hardware_accelerated: boolean;
  video_decoder: string;
  video_encoder: string;
}

/** An input's backup: an input with no backup of its own. */
export interface BackupInput {
  params?: Record<string, unknown> | null;
  program?: number | null;
  uri: string;
}

/** Where a source with a backup stands. */
export type BackupPhase = "ready" | "lost" | "on_backup" | "returning" | "main_back";

/** `source.backup.return` and `source.backup.stay`: the source by id. */
export interface BackupRequest {
  id: string;
}

/** `backup` on a source's status, present when it has `on_loss`. */
export interface BackupState {
  lost_ms?: number | null;
  never_live?: boolean;
  phase: BackupPhase;
  return_in_ms?: number | null;
  showing?: string | null;
  switch_in_ms?: number | null;
  warning?: string | null;
}

/** `scene.item.bind`. */
export interface BindRequest {
  draft?: string | null;
  item: string;
  param: string;
  prop: string;
  scene: string;
}

/** `feed.binding.add`: the fields of [`BindingSpec`], with anything else refused. */
export interface BindingAddRequest {
  feed: string;
  id?: string | null;
  join?: string | null;
  limit?: number | null;
  paused?: boolean;
  select?: string;
  template?: string | null;
  to: BindingTarget;
}

/** `feed.binding.set`: only what is named changes. */
export interface BindingSetRequest {
  id: string;
  join?: string | null;
  limit?: number | null;
  select?: string | null;
  template?: string | null;
  to?: BindingTarget | null;
}

/** A binding with what it last wrote. */
export interface BindingStatus {
  feed: string;
  id: string;
  join?: string | null;
  last_error?: string | null;
  last_write?: string | null;
  limit?: number | null;
  paused?: boolean;
  select?: string;
  template?: string | null;
  to: BindingTarget;
  value?: unknown;
  writes: number;
}

/** Where a binding writes. One of three shapes. */
export type BindingTarget = {
  path: string;
  source: string;
} | {
  field: string;
  graphic: string;
  item?: string | null;
} | {
  scene_param: string;
};

/** OBS's blend enum, so an import carries across unchanged. */
export type Blend = "normal" | "add" | "screen" | "multiply" | "lighten" | "darken" | "subtract";

/** How media crosses between a node and the core. */
export type BridgeTransport = "rtp" | "srt" | "whip";

/** What a batch costs, priced by the governor without taking anything. */
export interface BulkPlan {
  assumed_input: string;
  cost: Cost;
  fits: boolean;
  have: Cost;
}

/** What an importer is told before it reads the document. */
export interface Bundle {
  assets: BundleAsset[];
  bundle_version: number;
  canvas: Canvas;
  id: Id;
  name: string;
  requires: Requirement[];
  skipped?: string[];
  written_by: string;
}

/** One file carried in the bundle. */
export interface BundleAsset {
  id: Id;
  path: string;
  sha256: string;
  size: number;
}

/**
 * One bus: a mix of its own beside the programme.
 *
 * Three kinds, decided by two keys. With neither, it carries each source at
 * the level its `sends` give it (a source with no send is not on it). With
 * `minus`, it is the programme as heard, without that one source: a guest's
 * return. With `cue`, it carries the sources marked cue at unity, and the
 * programme while nothing is marked.
 */
export interface BusConfig {
  cue?: boolean;
  device?: string | null;
  gain?: number;
  id: string;
  minus?: string | null;
  muted?: boolean;
  name?: string | null;
  sends?: Record<string, unknown>;
}

/** `audio.bus.remove`, and anything else that names one bus. */
export interface BusIdRequest {
  id: string;
}

/**
 * `audio.bus.set`. Only what is named moves. `device: ""` stops playing it
 * on a sound card, and `minus: ""` makes a mix minus bus an ordinary one.
 */
export interface BusSetRequest {
  device?: string | null;
  gain?: number | null;
  id: string;
  minus?: string | null;
  muted?: boolean | null;
  name?: string | null;
}

/** One bus and what is using it. */
export interface BusStatus {
  cue?: boolean;
  device?: string | null;
  device_state?: string | null;
  gain?: number;
  id: string;
  kind: string;
  listen: string;
  minus?: string | null;
  muted?: boolean;
  name?: string | null;
  outputs?: string[];
  sends?: Record<string, unknown>;
}

/** `governor.calibrate`. */
export interface CalibrateRequest {
  confirm?: boolean;
}

export interface CalibrateResult {
  started: boolean;
}

/**
 * The output raster. One per collection in this release; 11 section 1 leaves
 * room for several.
 */
export interface Canvas {
  fps: number;
  height: number;
  width: number;
}

/** The canvas every source is scaled onto and every output leaves by. */
export interface CanvasInfo {
  fps: number;
  fps_fraction?: number[] | null;
  height: number;
  width: number;
}

export interface CellAssignment {
  h: number;
  index: number;
  source?: string | null;
  w: number;
  x: number;
  y: number;
}

/** `channel.certificate.generate`: a self signed certificate. */
export interface CertificateGenerateRequest {
  names?: string[];
}

/** The certificate RTMPS answers with. The private key never leaves the core. */
export interface CertificateInfo {
  created: string;
  fingerprint: string;
  names?: string[];
  source: string;
}

/** `channel.certificate.set`: a certificate and its private key, as PEM. */
export interface CertificateSetRequest {
  cert: string;
  key: string;
}

/** One thing an import does or would do. */
export interface Change {
  action: string;
  id: string;
  note?: string | null;
  part: string;
  to?: string | null;
}

/** A named place encoders publish to, over every protocol it has switched on. */
export interface Channel {
  app: string;
  auto_source: boolean;
  destinations?: Destination[];
  enabled: boolean;
  feed?: ChannelFeed;
  id: string;
  key_mode: KeyMode;
  keys: ChannelKey[];
  links?: ChannelLink[];
  name: string;
  protocols?: ChannelProtocol[];
  publish: ChannelPublish;
  rtmps?: Rtmps;
  streams: ChannelStream[];
}

/** `channel.add`. */
export interface ChannelAddRequest {
  app?: string | null;
  auto_source?: boolean | null;
  feed?: FeedRequest | null;
  key_mode?: KeyMode | null;
  name: string;
  protocols?: ChannelProtocol[] | null;
  secret?: string | null;
}

/** `headend.channel.add`: one channel or many, made in one go. */
export interface ChannelAddRequest2 {
  channels: HeadendChannel[];
  dry_run?: boolean;
}

/** What `channel.add` answers: the channel and its first key. */
export interface ChannelAdded {
  channel: Channel;
  key: NewKey;
}

/** A channel's backup input: an input with no backup of its own. */
export interface ChannelBackup {
  interface?: string | null;
  params?: Record<string, unknown>;
  program?: number | null;
  uri: string;
}

/** `headend.channel.bulk`: the same change to many channels. */
export interface ChannelBulkRequest {
  custom?: TranscodeProfile | null;
  enabled?: boolean | null;
  gpu?: GpuPick | null;
  interface?: string | null;
  names: string[];
  profile?: string | null;
  video_overrides?: VideoWant | null;
}

/** What an add, an update or a removal did. */
export interface ChannelChange {
  done: string[];
  dry_run: boolean;
  refused: ShowRefused[];
  restarted?: string[];
}

/** A channel as `headend.channel.list` answers it. */
export interface ChannelEntry {
  channel: HeadendChannel;
  detached_from?: string | null;
  follows?: string | null;
  on_gpu?: number | null;
  show?: string | null;
}

/** A channel's feed as a list shows it. */
export interface ChannelFeed {
  error?: string | null;
  kind: FeedKind;
  output?: string | null;
  retry_in_ms?: number | null;
  show?: string | null;
  state: FeedState;
  uri_host?: string | null;
}

/** The channel's HLS output, which every channel has. */
export interface ChannelHls {
  access?: string;
  segment_ms?: number;
  segments?: string;
  window?: number | null;
}

/** Where a channel's programme comes from. */
export interface ChannelInput {
  backup?: ChannelBackup | null;
  interface?: string | null;
  params?: Record<string, unknown>;
  program?: number | null;
  uri: string;
}

/** One key, as a list shows it. */
export interface ChannelKey {
  created: string;
  hint: string;
  id: string;
  imported?: boolean;
  label: string;
}

/** `channel.key.add`. */
export interface ChannelKeyAddRequest {
  id: string;
  label?: string | null;
  secret?: string | null;
}

/** `channel.key.remove`. */
export interface ChannelKeyRemoveRequest {
  id: string;
  key: string;
}

/** `channel.key.reveal`: one key of one channel. */
export interface ChannelKeyRevealRequest {
  id: string;
  key: string;
}

/** One link on a channel. */
export interface ChannelLink {
  id: string;
  label: string;
  place?: LinkPlace;
  shown: boolean;
  url: string;
}

/** `channel.link.add`. */
export interface ChannelLinkAddRequest {
  id: string;
  label: string;
  place?: LinkPlace | null;
  shown?: boolean | null;
  url: string;
}

/** `channel.link.remove`. */
export interface ChannelLinkRemoveRequest {
  id: string;
  link: string;
}

/** `channel.link.set`: only what is named moves. */
export interface ChannelLinkSetRequest {
  id: string;
  label?: string | null;
  link: string;
  place?: LinkPlace | null;
  shown?: boolean | null;
  url?: string | null;
}

/**
 * What `channel.link.*` answers: the channel's links, in the order a viewer
 * sees them.
 */
export interface ChannelLinks {
  channel: string;
  links: ChannelLink[];
}

/** `channel.list`. */
export interface ChannelList {
  certificate?: CertificateInfo | null;
  channels: Channel[];
  hosts?: string[];
  listeners?: Listener[];
  rtmp: RtmpInfo;
}

/** `headend.channel.remove` and `headend.channel.follow`. */
export interface ChannelNames {
  names: string[];
}

/**
 * One output beside the HLS one: a UDP multicast or unicast out, an SRT
 * or RTMP push.
 */
export interface ChannelOutput {
  copy?: boolean;
  id?: string;
  uri: string;
}

/**
 * A way a publisher reaches a channel. RTMPS is `Rtmps`, set apart
 * because it has a port of its own.
 */
export type ChannelProtocol = "rtmp" | "srt" | "whip";

/** Where an encoder is pointed. */
export interface ChannelPublish {
  addresses?: PublishAddress[];
  example: string;
  server: string;
}

/** What `channel.remove` answers. */
export interface ChannelRemoved {
  removed: string;
}

/** `channel.set`: only what is named moves. */
export interface ChannelSetRequest {
  app?: string | null;
  auto_source?: boolean | null;
  enabled?: boolean | null;
  feed?: FeedRequest | null;
  id: string;
  key_mode?: KeyMode | null;
  name?: string | null;
  protocols?: ChannelProtocol[] | null;
  rtmps?: Rtmps | null;
}

/** One stream on a channel. */
export interface ChannelStream {
  audio?: StreamAudio | null;
  dropped_gops?: number;
  from: string;
  key?: string | null;
  name: string;
  protocol?: string | null;
  relay?: string | null;
  since_ms: number;
  source?: string | null;
  source_error?: string | null;
  state: string;
  video?: StreamVideo | null;
}

/** `channel.thumbnail`. */
export interface ChannelThumbnailRequest {
  id: string;
  stream?: string | null;
  width?: number | null;
}

/** `headend.channel.update`: one channel, replaced whole. */
export interface ChannelUpdateRequest {
  channel: HeadendChannel;
  name: string;
}

/** One key this call changed, and when the change takes effect. */
export interface ConfigChanged {
  applies: Applies;
  key: string;
  note?: string | null;
}

export interface ConfigGetRequest {
  keys?: string[];
}

export interface ConfigGetResult {
  keys: ConfigKey[];
  needs_restart: string[];
  path: string;
}

/** One setting as `config.get` reports it. */
export interface ConfigKey {
  applies: Applies;
  default: unknown;
  key: string;
  overridden_by?: string | null;
  pending: boolean;
  secret: boolean;
  set?: boolean | null;
  source: string;
  value: unknown;
}

export interface ConfigResetRequest {
  dry_run?: boolean;
  keys: string[];
}

export interface ConfigSetRequest {
  dry_run?: boolean;
  values: Record<string, unknown>;
}

/** What `config.set` and `config.reset` answer with. */
export interface ConfigSetResult {
  applied: string[];
  changed: ConfigChanged[];
  dry_run: boolean;
  needs_restart: string[];
  next_source: string[];
  path: string;
  unchanged: string[];
}

/** Whether destructive calls need a confirm round trip first. */
export type ConfirmPolicy = "none" | "required";

/**
 * How the bytes leave. Decides which codecs are allowed: FLV carries H.264
 * (and HEVC and AV1 in enhanced RTMP), WebRTC wants VP8, VP9, H.264 or AV1.
 */
export type Container = "flv" | "mpeg-ts" | "mp4-fragmented" | "mkv" | "hls" | "ll-hls" | "dash" | "rtp" | "webrtc";

export type ConversionPhase = "running" | "done" | "failed";

/** One conversion, in flight or remembered after it finished. */
export interface ConversionState {
  error?: string | null;
  output?: string | null;
  progress: number;
  state: ConversionPhase;
}

/** `core.info`: what this core is, what it can do, and where its edges are. */
export interface CoreInfo {
  api_compatible: number;
  api_level: number;
  canvas: CanvasInfo;
  client_id?: string | null;
  core: string;
  executable?: string | null;
  features: string[];
  limits: Limits;
  rehearsal: boolean;
  restart?: RestartInfo;
  started_ms?: number | null;
  supervised?: boolean;
  tls?: TlsInfo | null;
  token?: TokenInfo | null;
  ui?: UiDefaults | null;
  version: string;
}

/** What running one piece of work costs, in units the governor adds up. */
export interface Cost {
  cpu_millicores: number;
  device_millis: number;
  device_sessions: number;
  egress_kbps: number;
  memory_mib: number;
}

export interface CpuUse {
  cores: number;
  measured_millicores?: number | null;
  room_millicores: number;
  used_millicores: number;
}

/** The scene `scene.create_from` made, and what it did on the way. */
export interface CreateFromAnswer {
  added?: string[];
  canvas: Canvas;
  color?: string | null;
  findings?: Finding[];
  geometry: Geometry[];
  id: Id;
  key?: string | null;
  key_from?: string | null;
  name: string;
  records: ProtocolRecord[];
}

export interface CreateFromRequest {
  layout?: string | null;
  name?: string | null;
  settings?: Record<string, unknown>;
  sources: string[];
}

/**
 * How much of the content's own pixels to trim, normalised 0 to 1 so it
 * survives a canvas change. vMix and CasparCG do this; OBS crops in pixels,
 * which is why an OBS collection moved from 1080p to 720p loses its crops.
 */
export interface Crop {
  bottom: number;
  left: number;
  right: number;
  top: number;
}

/** `audio.cue.set`: mark or clear one source for the cue bus. */
export interface CueSetRequest {
  cue: boolean;
  solo?: boolean;
  source: string;
}

/**
 * `filter.cutout`. A page asks while a cutout it can see is new, so it can
 * say the cutout is on its way rather than show a camera that looks as if
 * nothing happened.
 */
export interface CutoutReadiness {
  error?: string | null;
  preparing: number;
  running: number;
}

/** Whether an interlaced picture is made progressive. */
export type Deinterlace = "off" | "on" | "auto";

/** How a deinterlace makes the lines of the field it does not have. */
export type DeinterlaceMethod = "yadif" | "greedyh" | "linear";

/** What an imported `transcoder deinterlace=false` does. */
export type DeinterlaceMode = "auto" | "file";

/**
 * One destination as a client sees it. The key never appears: `has_key`
 * says whether there is one.
 */
export interface Destination {
  enabled: boolean;
  error?: string | null;
  file?: RecordingFile | null;
  has_key: boolean;
  id: string;
  kbps: number;
  key_hint?: string | null;
  label: string;
  params?: HlsOutputParams | null;
  plan?: DestinationPlan | null;
  platform: string;
  playback?: Playback | null;
  reconnects: number;
  refused?: DestinationRefusal | null;
  rendition?: RenditionChoice | null;
  server?: string | null;
  since_ms: number;
  state: DestinationState;
  stream: string;
  uri_host: string;
  watch?: WatchWays | null;
}

/** Copied as it arrives, or converted. */
export type DestinationMode = "copy" | "transcode";

/** The plan's answer for one destination. */
export interface DestinationPlan {
  audio?: AudioShape | null;
  encoder?: string | null;
  encoder_reason?: string | null;
  mode: DestinationMode;
  nodes: string[];
  reason: string;
  stream: string;
  video?: VideoShape | null;
}

/**
 * Why a destination that asked for a rendition is not sending, and what
 * would. `error` on the destination carries the same sentence.
 */
export interface DestinationRefusal {
  advice?: RenditionAdvice[];
  code: string;
  have?: Cost | null;
  message: string;
  need?: Cost | null;
}

/** Where a destination has got to. */
export type DestinationState = "off" | "waiting" | "connecting" | "live" | "reconnecting" | "failed";

/**
 * `channel.destination.to_output`. Send the programme where a channel's
 * destination points, with its key and format, without the key ever
 * leaving the core.
 */
export interface DestinationToOutputRequest {
  destination: string;
  id: string;
  remove?: boolean;
  show?: string | null;
}

export interface Detected {
  found?: string | null;
  installed: boolean;
  name: string;
  tool: AgentTool;
}

/** What an imported `transcoder deviceid=N` does. */
export type DeviceIdMode = "spread" | "file";

/** One device token, without its secret. */
export interface DeviceToken {
  created: string;
  id: string;
  label: string;
  scope: Scope;
}

/** Use of one hardware device by a plan. */
export interface DeviceTotal {
  millis: number;
  sessions: number;
}

export interface DeviceUse {
  id: string;
  kind: string;
  room_millis: number;
  sessions_max?: number | null;
  sessions_used: number;
  used_millis: number;
}

export interface DiscoverAnswer {
  found: Found[];
}

/** `device.discover`. */
export interface DiscoverRequest {
  timeout_ms?: number | null;
}

export interface DiscoverRequest2 {
  timeout_ms?: number | null;
}

/** `scene.edit.begin`. */
export interface DraftRecord {
  base_seq: number;
  draft: string;
  live: boolean;
  owner?: string | null;
  scene: string;
  view?: SceneView | null;
}

/** `scene.edit.apply` and `discard`. */
export interface DraftRequest {
  draft: string;
}

export interface DuplicateSceneRequest {
  name?: string | null;
  scene: string;
}

/** `source.duplicate`. */
export interface DuplicateSourceRequest {
  id: string;
  name?: string | null;
  new_id?: string | null;
}

/** `scene.edit.begin`. */
export interface EditBeginRequest {
  live?: boolean;
  scene: string;
}

/** Where a rendition's picture is encoded, when it must be one or the other. */
export type EncoderPick = "gpu" | "cpu";

export interface EnrolRequest {
  address?: string | null;
  name: string;
  ttl_secs?: number | null;
}

/**
 * One thing a client can offer as a button. `label` is the button's text,
 * `kind` says what pressing it does, and the other fields are the ones that
 * kind uses. Flat rather than an enum with data, so every generated client
 * reads every field.
 */
export interface ErrorAction {
  after_ms?: number | null;
  applies?: string | null;
  command?: string | null;
  dialog?: string | null;
  key?: string | null;
  kind: ActionKind;
  label: string;
  name?: string | null;
  panel?: string | null;
  piece?: string | null;
  value?: unknown;
}

/** `replay.event.delete`, and anything else that names one event. */
export interface EventIdRequest {
  id: string;
}

/** `replay.event.list`. */
export interface EventList {
  events: ReplayEvent[];
}

/** `replay.event.rename`. */
export interface EventRenameRequest {
  id: string;
  name: string;
}

export interface ExportRequest {
  include_media?: boolean;
  include_secrets?: boolean;
  name?: string | null;
  page?: unknown;
}

/** `scene.export`. */
export interface ExportRequest2 {
  collection?: string | null;
  format?: string | null;
  path?: string | null;
}

/**
 * The `ext` table from 03 section 6.
 *
 * Every key is off by default. A terminal UI takes meters and tally and
 * declines multiview; a Stream Deck takes tally only; an agent takes nothing.
 */
export interface Ext {
  agent?: AgentExt | null;
  meters?: boolean;
  multiview?: MultiviewExt | null;
  positions?: boolean;
  preview?: PreviewExt | null;
  programme?: ProgrammeExt | null;
  tally?: boolean;
  telemetry?: TelemetryExt | null;
  [key: string]: unknown;
}

/** `feed.add`: the fields of [`FeedSpec`], with anything else refused. */
export interface FeedAddRequest {
  address: string;
  format?: FeedFormat;
  headers?: Record<string, unknown>;
  id: string;
  interval_s?: number | null;
  paused?: boolean;
  timeout_s?: number | null;
}

/**
 * How the body is read. `auto` decides from the content type and the first
 * byte; `sse` reads an `http(s)` address as a Server-Sent Events stream.
 */
export type FeedFormat = "auto" | "json" | "rss" | "csv" | "text" | "sse";

/** `feed.remove` and `feed.binding.remove`. */
export interface FeedIdRequest {
  id: string;
}

/** Which of the three a channel has. */
export type FeedKind = "programme" | "encoder" | "pull";

/** `feed.list`. */
export interface FeedList {
  bindings: BindingStatus[];
  feeds: FeedStatus[];
}

/**
 * The three ways a channel is fed, as `channel.add` and `channel.set`
 * take them: `{"kind": "programme"}`, `{"kind": "encoder"}` or
 * `{"kind": "pull", "url": "rtmp://..."}`.
 */
export type FeedRequest = {
  kind: "programme";
  show?: string | null;
} | {
  kind: "encoder";
} | {
  kind: "pull";
  url: string;
};

/** `feed.set`: only what is named changes. */
export interface FeedSetRequest {
  address?: string | null;
  format?: FeedFormat | null;
  headers?: Record<string, unknown> | null;
  id: string;
  interval_s?: number | null;
  timeout_s?: number | null;
}

/** How the feed is doing. */
export type FeedState = "live" | "waiting" | "connecting" | "reconnecting" | "off";

/** Where a feed is. */
export type FeedState2 = "paused" | "starting" | "ok" | "failing";

/** A feed with what it has been doing. */
export interface FeedStatus {
  address: string;
  bytes: number;
  failures: number;
  fetches: number;
  format?: FeedFormat;
  headers?: Record<string, unknown>;
  id: string;
  interval_s?: number | null;
  kind: string;
  last_change?: string | null;
  last_error?: string | null;
  last_fetch?: string | null;
  not_modified: number;
  paused?: boolean;
  state: FeedState2;
  timeout_s?: number | null;
}

/**
 * `feed.test`: fetch once and show what a selection picks.
 *
 * Give `id` for a feed that exists, or `address` (with `format`, `headers`
 * and `timeout_s` if it needs them) for one that does not yet. Nothing is
 * stored and nothing is written.
 */
export interface FeedTestRequest {
  address?: string | null;
  format?: FeedFormat | null;
  fresh?: boolean;
  headers?: Record<string, unknown>;
  id?: string | null;
  join?: string | null;
  limit?: number | null;
  select?: string;
  template?: string | null;
  timeout_s?: number | null;
}

/** What `feed.test` found. */
export interface FeedTestResult {
  bytes: number;
  format: FeedFormat;
  keys: string[];
  paths: PathExample[];
  preview: unknown;
  selected?: unknown;
  took_ms: number;
  value?: unknown;
}

/** What a field holds. */
export type FieldType = "text" | "color" | "image";

/** One field and what it shows now. */
export interface FieldValue {
  default: string;
  fit?: number | null;
  label: string;
  name: string;
  set: boolean;
  type: FieldType;
  value: string;
}

/** One file a setup writes. */
export interface FileWrite {
  action: Action;
  backup?: string | null;
  path: string;
  what: string;
}

/** One filter in an item's chain. */
export interface Filter {
  enabled?: boolean;
  name?: string | null;
  params?: unknown;
  type: string;
}

/** `filter.remove`, and anything else that names one filter. */
export interface FilterIdRequest {
  id: string;
}

export interface FilterListing {
  filters: FilterRecord[];
}

/** One filter as the core reports it. */
export interface FilterRecord {
  id: string;
  params?: Record<string, unknown>;
  side: string;
  source?: string | null;
  type: string;
}

export interface FilterRemoved {
  removed: string;
}

/** A source filter that had to be copied onto each placement. */
export interface FilterReport {
  filter: string;
  obs_type: string;
  placements: string[];
  source: string;
}

/** One thing the validator found. */
export interface Finding {
  code: string;
  detail?: unknown;
  items?: Id[];
  message: string;
  scene?: Id | null;
  severity: Severity;
}

/** How a picture goes into a size of another shape. */
export type Fit = "pad" | "crop" | "stretch";

/**
 * How content fills its frame. SVG's vocabulary, which replaces OBS's seven
 * bounds types and maps onto `sizing-policy` on a `glvideomixer` pad.
 */
export type Fit2 = "none" | "contain" | "cover" | "stretch" | "fit-width" | "fit-height" | "max";

/**
 * Content on the wire. The same four shapes as the tree, except that a group
 * names no children: they are records whose parent is the group.
 */
export type FlatContent = {
  source: string;
  type: "source";
} | {
  overrides?: Record<string, unknown>;
  ref: Id;
  type: "ref";
} | {
  graphic: string;
  params?: unknown;
  type: "graphic";
} | {
  type: "group";
};

/** `event/flush`: the end of a batch. A client renders here and not before. */
export interface Flush {
  seq: number;
}

/** One thing found on the network. */
export interface Found {
  address: string;
  api: number;
  name: string;
  role: string;
}

/** A frame rate as a fraction, so 29.97 is exact. */
export interface Fps {
  den: number;
  num: number;
}

/** The rectangle an item is fitted into. */
export interface Frame {
  h: number;
  w: number;
}

/** `fx.assign`: the transition a take uses when it names none. */
export interface FxAssignRequest {
  scene?: string | null;
  transition?: string | null;
}

/** What `fx.assign` keeps, in the library's `assign.json`. */
export interface FxAssignments {
  default?: string | null;
  scenes?: Record<string, unknown>;
}

/** How a clip is put over the picture. */
export type FxBlend = "normal" | "screen" | "add" | "luma";

/** One item in `fx.list`: the manifest, and what this machine makes of it. */
export interface FxEntry {
  blend?: FxBlend;
  coverage?: number | null;
  cut_at_measured_ms?: number | null;
  cut_at_ms?: number | null;
  dir: string;
  duration_ms: number;
  effect?: boolean;
  file: string;
  invert?: boolean;
  kind: FxKind;
  licence?: string | null;
  name: string;
  note?: string | null;
  origin: string;
  preview: string;
  runs?: string | null;
  softness?: number | null;
  source?: string | null;
  title?: string;
  transition?: boolean;
}

/** `fx.fire`: play an effect over the programme once. */
export interface FxFireRequest {
  blend?: FxBlend | null;
  name: string;
  opacity?: number | null;
}

/** What `fx.fire` answers. */
export interface FxFired {
  duration_ms: number;
  name: string;
}

/** `fx.import`: a file, a folder or a zip on the mixer's machine. */
export interface FxImportRequest {
  blend?: FxBlend | null;
  cut_at_ms?: number | null;
  kind?: FxKind | null;
  name?: string | null;
  path: string;
  replace?: boolean;
}

/** What `fx.import` answers. */
export interface FxImported {
  imported: FxEntry[];
  skipped?: FxSkipped[];
}

/** What a file is, which decides how it is drawn. */
export type FxKind = "stinger" | "overlay" | "matte" | "shader";

/** What `fx.list` answers. */
export interface FxList {
  assigned?: FxAssignments;
  errors?: string[];
  fx: FxEntry[];
  gpu: boolean;
}

/** `fx.list`. */
export interface FxListRequest {
  role?: string | null;
}

/** `fx.get`, `fx.remove` and `fx.preview`: one item by name. */
export interface FxNameRequest {
  name: string;
}

/** What `fx.preview` answers: a strip of frames side by side in one JPEG. */
export interface FxPreview {
  duration_ms: number;
  frame_height: number;
  frame_width: number;
  frames: number;
  name: string;
  url: string;
}

/** `fx.set`: change what an item does. Only what is named moves. */
export interface FxSetRequest {
  blend?: FxBlend | null;
  cut_at_ms?: number | null;
  duration_ms?: number | null;
  effect?: boolean | null;
  invert?: boolean | null;
  name: string;
  softness?: number | null;
  title?: string | null;
  transition?: boolean | null;
}

export interface FxSkipped {
  file: string;
  reason: string;
}

/** What `plugin.gallery` answers with. */
export interface Gallery {
  marketplaces: GalleryMarketplace[];
  offline: boolean;
  platform: string;
  plugins: GalleryEntry[];
}

/** `gallery.duplicate`. */
export interface GalleryDuplicateRequest {
  id?: string;
  name?: string | null;
}

/** `gallery.edit`: change what is said about an item, or its field values. */
export interface GalleryEditRequest {
  description?: string | null;
  id?: string;
  name?: string | null;
  tags?: unknown;
  values?: Record<string, unknown> | null;
  zone?: string | null;
}

/** One plugin, as a gallery card and its detail view show it. */
export interface GalleryEntry {
  author?: string;
  bundled: boolean;
  description: string;
  downloads?: number | null;
  featured?: boolean;
  fit: string;
  fit_detail: string;
  homepage?: string;
  icon?: string;
  install: string;
  installed: boolean;
  installed_version?: string | null;
  kinds: string[];
  license?: string;
  marketplace: string;
  media?: GalleryMedia[];
  name: string;
  preview?: string;
  repository?: string;
  runs_here: boolean;
  screenshots?: string[];
  signed: boolean;
  stars?: number | null;
  tags?: string[];
  thumbnail?: string;
  tier: string;
  title: string;
  update: boolean;
  updated?: string;
  version?: string;
  versions?: string[];
}

/** `gallery.export`: items as one zip to carry to another mixer. */
export interface GalleryExportRequest {
  ids?: unknown;
  path?: string | null;
}

/** The answer to `gallery.export`. */
export interface GalleryExported {
  ids: string[];
  path: string;
  size_bytes: number;
  url: string;
}

/** One item by id: `gallery.remove`. */
export interface GalleryIdRequest {
  id?: string;
}

/** `gallery.import`: files made elsewhere, checked one by one. */
export interface GalleryImportRequest {
  data?: string | null;
  filename?: string | null;
  path?: string | null;
  replace?: boolean;
}

/** The answer to `gallery.import`. */
export interface GalleryImported {
  added: GalleryItem[];
  refused: Refused[];
}

/** One item, as `gallery.list` describes it. */
export interface GalleryItem {
  description?: string;
  fields?: TemplateField[];
  id: string;
  kind: GalleryKind;
  made_by?: string;
  moves: boolean;
  moving?: string | null;
  name: string;
  origin: Origin;
  placed?: string[];
  saved?: string;
  tags?: string[];
  transparent: boolean;
  uri?: string | null;
  values?: Record<string, unknown>;
  zone: Zone;
}

/** What an item is, which decides how it is drawn and how it is added. */
export type GalleryKind = "template" | "image" | "clip" | "html" | "ograf" | "ticker" | "text" | "set" | "transition" | "effect";

/** The answer to `gallery.list`. */
export interface GalleryList {
  dir: string;
  errors?: string[];
  items: GalleryItem[];
  total: number;
}

/** `gallery.list`. */
export interface GalleryListRequest {
  kind?: string | null;
  limit?: number | null;
  query?: string | null;
}

/** One marketplace the gallery read. */
export interface GalleryMarketplace {
  fetched: number;
  name: string;
  problem?: string | null;
  source: string;
  title?: string;
}

/** One picture or clip in a plugin's gallery. */
export interface GalleryMedia {
  type: string;
  url: string;
}

/**
 * `gallery.place`: add an item to a scene in its zone. Hidden unless
 * `visible`; `gallery.show` takes it on air.
 */
export interface GalleryPlaceRequest {
  camera?: string | null;
  id?: string;
  scene?: string | null;
  screen?: string | null;
  values?: Record<string, unknown> | null;
  visible?: boolean | null;
  zone?: string | null;
}

/** The answer to `gallery.place`. */
export interface GalleryPlaced {
  id: string;
  item?: string | null;
  new_scene: boolean;
  next: string;
  scene: string;
  source?: string | null;
  updated: boolean;
  visible: boolean;
}

/** The answer to `gallery.preview`. */
export interface GalleryPreview {
  caption: string;
  encoding: string;
  format: string;
  from: string;
  height: number;
  id: string;
  image: string;
  width: number;
}

/** `gallery.preview`: a picture of an item, drawn on demand. */
export interface GalleryPreviewRequest {
  background?: string | null;
  id?: string;
  values?: Record<string, unknown> | null;
  width?: number | null;
}

/** `plugin.gallery`. */
export interface GalleryRequest {
  refresh?: boolean;
}

/**
 * `gallery.save`: one call for any kind. Give exactly one of `svg`, `html`,
 * `data`, `file`, `source` or `set`; the kind is worked out from it.
 */
export interface GallerySaveRequest {
  data?: string | null;
  description?: string | null;
  file?: string | null;
  filename?: string | null;
  files?: Record<string, unknown> | null;
  html?: string | null;
  kind?: string | null;
  made_by?: string | null;
  moves?: boolean | null;
  name?: string;
  replace?: boolean;
  set?: SetSpec | null;
  source?: unknown;
  svg?: string | null;
  tags?: unknown;
  transparent?: boolean | null;
  values?: Record<string, unknown> | null;
  zone?: string | null;
}

/** The answer to `gallery.save`, `gallery.edit` and `gallery.duplicate`. */
export interface GallerySaved {
  item: GalleryItem;
  next: string;
  path: string;
  redrawn?: string[];
  warnings?: string[];
}

/** `gallery.show`: take a placed item on air, or off. */
export interface GalleryShowRequest {
  id?: string;
  scene?: string | null;
  visible?: boolean | null;
}

/** The answer to `gallery.show`. */
export interface GalleryShown {
  item: string;
  scene: string;
  took?: boolean;
  visible: boolean;
}

/** One item's derived box. */
export interface Geometry {
  height: number;
  item: Id;
  opacity: number;
  path: string;
  source?: string | null;
  source_height: number;
  source_width: number;
  width: number;
  x: number;
  y: number;
}

/** `program.golive`: add the page, add the destination, take the page. */
export interface GoLiveRequest {
  id?: string | null;
  rtmp?: string | null;
  superimpose?: string | null;
  url: string;
}

/** What `program.golive` answers with. */
export interface GoLiveResult {
  output?: string | null;
  source: string;
  state: SourceState;
}

/** `governor.status`. */
export interface GovernorStatus {
  calibrated_at?: number | null;
  calibrating?: boolean;
  cpu: CpuUse;
  devices: DeviceUse[];
  egress_kbps: number;
  fingerprint?: string | null;
  ingress_kbps?: number;
  shed: ShedNote[];
}

/** One GPU: what it is, its newest reading and the ones before it. */
export interface GpuDevice {
  channels?: string[];
  driver?: string | null;
  history?: GpuSample[];
  index: number;
  name: string;
  now: GpuSample;
}

/** One show or channel `gpu.rebalance` placed. */
export interface GpuMove {
  from?: number | null;
  id: string;
  to: number;
}

/**
 * Which NVIDIA GPU a rendition's decode, scale and encode run on: a CUDA
 * device index (0 is the first card), or `"auto"`, the card with the least
 * work when the channel starts. All three steps stay on that one card, so
 * a picture never crosses from one card's memory to another's.
 */
export type GpuPick = number | GpuWord;

/** `gpu.rebalance`'s answer. */
export interface GpuRebalance {
  dry_run: boolean;
  gpus: number[];
  kept: number;
  moved: GpuMove[];
}

/** `gpu.rebalance`. */
export interface GpuRebalanceRequest {
  dry_run?: boolean;
  only?: string[] | null;
}

/** One reading of one GPU. A number the driver would not give is left out. */
export interface GpuSample {
  at_ms: number;
  decoder_pct?: number | null;
  encoder_fps?: number | null;
  encoder_pct?: number | null;
  encoder_sessions?: number | null;
  fan_pct?: number | null;
  gpu_pct?: number | null;
  graphics_mhz?: number | null;
  memory_mhz?: number | null;
  memory_total_mib?: number | null;
  memory_used_mib?: number | null;
  power_limit_w?: number | null;
  power_w?: number | null;
  temperature_c?: number | null;
  video_mhz?: number | null;
}

/** `gpu.status`'s answer. */
export interface GpuStatus {
  every_ms: number;
  gpus: GpuDevice[];
  note?: string | null;
  source: string;
}

/** `gpu.status`. */
export interface GpuStatusRequest {
  since_ms?: number | null;
}

/** The one word [`GpuPick`] takes. */
export type GpuWord = "auto";

/** `scene.graphic.list`. */
export interface GraphicListing {
  graphics: GraphicType[];
}

/** One graphic this core can place, as the catalogue has it. */
export interface GraphicType {
  designer?: unknown;
  manifest: string;
  ograf: Ograf;
  plugin: string;
  provide: string;
  type_id: string;
}

/** `source.group`. */
export interface GroupSourcesRequest {
  name?: string | null;
  sources: string[];
}

/** What `guest.invite.list` answers, and the payload of `event/guest.changed`. */
export interface GuestList {
  guests: Invite[];
  max_guests: number;
  talkback: TalkbackState;
}

/** Where a guest is. */
export type GuestState = "invited" | "joining" | "live" | "gone";

/** One channel. */
export interface HeadendChannel {
  custom?: TranscodeProfile | null;
  enabled?: boolean;
  gpu?: number | null;
  hls?: ChannelHls;
  input: ChannelInput;
  name: string;
  origin?: string | null;
  outputs?: ChannelOutput[];
  profile?: string;
  title?: string | null;
  video_overrides?: VideoWant | null;
}

/** An encoder this machine has, for the profile editor's choice. */
export interface HeadendEncoder {
  codec: string;
  id: string;
  on: string;
}

/** `headend.export`: the channels kept here in Flussonic's config language. */
export interface HeadendExport {
  notes?: string[];
  text: string;
}

/** `headend.import`'s answer: the report, then what was made. */
export interface HeadendImportReport {
  converted: number;
  copied: number;
  disabled: number;
  dry_run: boolean;
  following?: string | null;
  notes: ImportNote[];
  shows: ShowAddManyResult;
  source: string;
  streams: ImportedStream[];
}

/** `headend.import`. One of `text` and `path`. */
export interface HeadendImportRequest {
  deinterlace?: DeinterlaceMode | null;
  deviceid?: DeviceIdMode | null;
  dry_run?: boolean | null;
  path?: string | null;
  text?: string | null;
}

/** `headend.channel.list`. */
export interface HeadendSetup {
  channels: ChannelEntry[];
  encoders: HeadendEncoder[];
  following?: string | null;
  gpus?: number[];
  profiles: TranscodeProfile[];
}

/** `headend.status`: whether this station runs in headend mode. */
export interface HeadendStatus {
  file?: string | null;
  following: boolean;
  listeners?: string[];
  log?: string | null;
  note: string;
  shows: number;
  streams: number;
}

/**
 * Everything in the document that is not a scene or an item: the name, the
 * canvas, the collection's parameters, the transitions it carries, the assets
 * and the source labels.
 *
 * It is not a record and it has no id, so it cannot be diffed the way the
 * tree is. It is carried whole, because it is small and because the
 * alternative is that a command touching only the header produces an empty
 * patch and is thrown away by `edit`, which is exactly what used to happen to
 * `scene.params.set`, `source.set` and `source.group`: all three answered with
 * the change and none of them kept it.
 */
export interface Header {
  assets?: Record<string, unknown>;
  canvas: Canvas;
  name: string;
  params: unknown;
  sources?: Record<string, unknown>;
  transitions?: Transition2[];
}

/** The header as it was and as it is. */
export interface HeaderChange {
  after: Header;
  before: Header;
}

/** A show's health. */
export interface Health {
  alarms: Alarm[];
  state: HealthState;
}

/**
 * `event/health`, from a show that composites, about itself. The station
 * sends it on to clients as `event/show.health` with the show's id.
 */
export interface HealthEvent {
  health: Health;
}

/** The one word a monitoring wall colours a row by. */
export type HealthState = "ok" | "warning" | "alarm" | "off";

/** `program.history`. */
export interface HistoryRequest {
  limit?: number | null;
}

/** `scene.undo` and `scene.redo`. */
export interface HistoryRequest2 {
  force?: boolean;
}

/** `scene.undo` and `scene.redo`. */
export interface HistoryStep {
  patch: Patch;
  redo: number;
  undo: number;
}

/** An `hls://` output's params, as an `hls/output` takes them. */
export interface HlsOutputParams {
  access?: string | null;
  low_latency?: boolean | null;
  open_public?: boolean | null;
  part_ms?: number | null;
  segment_ms?: number | null;
  segments?: string | null;
  viewer_key?: string | null;
  window?: number | null;
}

/** A UUID in the hyphenated form. Minted ids are version 7 (time ordered); ids derived from a layout are version 8. */
export type Id = string;

/**
 * An id on its own: `source.get`, `source.remove`, `output.remove`,
 * `output.reconnect`, `media.remove`.
 */
export interface IdRequest {
  id: string;
}

/** A line the import read and does not act on, or acts on differently. */
export interface ImportNote {
  kind: string;
  line: number;
  scope: string;
  what: string;
}

export interface ImportObsRequest {
  add_sources?: boolean;
  content?: string | null;
  path?: string | null;
}

export interface ImportReport {
  config_toml?: string | null;
  filters_added?: string[] | null;
  filters_duplicated?: FilterReport[];
  items: number;
  scenes: string[];
  skipped: string[];
  source_report?: SourceReport[];
  sources: string[];
  sources_added?: string[] | null;
  sources_not_added?: SourceNotAdded[] | null;
}

export interface ImportRequest {
  dry_run?: boolean | null;
  file: unknown;
  machine?: boolean;
  mode?: Mode;
}

/** `scene.import`. */
export interface ImportRequest2 {
  path: string;
}

/** What `scene.import` answers with. */
export interface ImportedReport {
  assets_at?: string | null;
  bundle: Bundle;
  items: number;
  missing_plugins?: string[];
  relink?: Relink[];
  scenes: string[];
}

/** One `stream` of the config, as the show it becomes. */
export interface ImportedStream {
  copy: boolean;
  disabled: boolean;
  input: unknown;
  name: string;
  outputs: unknown[];
  title?: string | null;
}

/**
 * What a show without compositing takes in. A show that composites makes
 * its input its one source.
 */
export interface InputSpec {
  backup?: BackupInput | null;
  params?: Record<string, unknown> | null;
  program?: number | null;
  uri: string;
}

/** What the input is doing, as the host last counted it. */
export interface InputStats {
  audio_channels?: number;
  audio_codec?: string | null;
  audio_peak_db?: number | null;
  cc_errors?: number;
  fps?: number;
  height?: number;
  kbps?: number;
  keyframe_ms?: number | null;
  last_frame_ms?: number | null;
  packets_lost?: number;
  video_codec?: string | null;
  width?: number;
}

/** One running instance and its cost. */
export interface InstanceRecord {
  buffers_dropped: number;
  cpu_percent?: number | null;
  instance: string;
  media_latency_ms?: number | null;
  pid?: number | null;
  plugin: string;
  provide: string;
  restarts: number;
  rss_bytes?: number | null;
  state: string;
}

/** One invite, without its key. */
export interface Invite {
  bus: string;
  created: string;
  expires: string;
  id: string;
  name: string;
  source: string;
  state: GuestState;
  talkback: boolean;
}

/** `guest.invite.create`. */
export interface InviteCreateRequest {
  base?: string | null;
  expires_in_secs?: number | null;
  id?: string | null;
  name: string;
}

/** What `guest.invite.create` answers. */
export interface InviteCreated {
  id: string;
  invite: Invite;
  link: string;
  note?: string | null;
  qr_svg: string;
}

/** `guest.invite.revoke` and `guest.invite.link`. */
export interface InviteIdRequest {
  id: string;
}

/** The link to send a guest, and the same as a QR code. */
export interface InviteLink {
  id: string;
  link: string;
  note?: string | null;
  qr_svg: string;
}

/** What `guest.invite.revoke` answers. */
export interface InviteRevoked {
  revoked: Invite;
}

export type ItemEdge = "left" | "right" | "top" | "bottom";

/** `scene.item.filter.set` and `remove`. */
export interface ItemFilterRequest {
  draft?: string | null;
  enabled?: boolean | null;
  filter: string;
  item: string;
  params?: Record<string, unknown>;
  scene: string;
}

/**
 * An item's props, which is an `Item` with the children lifted out into their
 * own records.
 */
export interface ItemProps {
  audio: Audio;
  bind?: Record<string, unknown>;
  blend: Blend;
  content: FlatContent;
  crop: Crop;
  enter?: ItemTransition | null;
  exit?: ItemTransition | null;
  filters?: Filter[];
  locked: boolean;
  name?: string | null;
  opacity: number;
  transform: Transform;
  visible: boolean;
}

/** Anything that names one item. */
export interface ItemRequest {
  draft?: string | null;
  item: string;
  scene: string;
}

/** `scene.item.schema`. */
export interface ItemSchemaRequest {
  type: string;
}

/** One way on or off the canvas for one item. */
export interface ItemTransition {
  duration_ms?: number;
  easing?: string | null;
  edge?: ItemEdge | null;
  on_take?: boolean;
  type: ItemTransitionKind;
}

export type ItemTransitionKind = "cut" | "fade" | "slide" | "zoom" | "wipe" | "hold";

/**
 * `scene.item.align`, `distribute`, `fit_to_canvas`, `cover_canvas`,
 * `arrange_grid`, `match_size`, `group`.
 */
export interface ItemsRequest {
  axis?: string | null;
  cols?: number | null;
  draft?: string | null;
  duration_ms?: number | null;
  easing?: string | null;
  edge?: string | null;
  items: string[];
  name?: string | null;
  scene: string;
  seq?: number | null;
  to?: string | null;
}

/** What `channel.key.add` answers. */
export interface KeyAdded {
  key: NewKey;
}

export interface KeyColor {
  color: string;
  found: string;
  share?: number | null;
}

export interface KeyColorRequest {
  id: string;
  screen?: string | null;
  x?: number | null;
  y?: number | null;
}

/** The keys on air, bottom first. */
export interface KeyListing {
  keys: KeyRecord[];
}

/** How a publisher gives its key. */
export type KeyMode = "query" | "stream";

export interface KeyRecord {
  id: string;
  name: string;
}

/**
 * What `channel.key.reveal` answers: the key itself, and nothing a list
 * would carry.
 */
export interface KeyRevealed {
  secret: string;
}

/** `program.key.set`. */
export interface KeySetRequest {
  on: boolean;
  scene: string;
  transition?: Transition | null;
}

/** A custom ladder. */
export interface LadderRef {
  ladder: RenditionRequest[];
}

/** A scene's geometry, for copying onto another one. */
export interface Layout {
  canvas: Canvas;
  items: LayoutItem[];
  scene: string;
}

/** `scene.layout.copy` and `paste`. */
export interface LayoutClipboardRequest {
  layout?: unknown;
  match?: string | null;
  scene: string;
}

export interface LayoutInfo {
  description: string;
  name: string;
  params: unknown;
  sources: string[];
}

/**
 * One item's geometry: everything about where it sits and nothing about what
 * it shows.
 */
export interface LayoutItem {
  crop: Crop;
  name?: string | null;
  opacity: number;
  transform: Transform;
  visible: boolean;
}

export interface LayoutListing {
  layouts: LayoutInfo[];
}

/**
 * The ceilings a client should plan against rather than discover by being
 * refused.
 */
export interface Limits {
  event_queue: number;
  max_call_secs: number;
  max_gain: number;
  max_idempotency_key_bytes: number;
  max_upload_bytes: number;
}

/** Where on the watch page a link's button sits. */
export type LinkPlace = "below" | "over";

/** One listener a channel needs, and whether it is open now. */
export interface Listener {
  because: string[];
  last_port?: number | null;
  loopback?: boolean;
  open: boolean;
  port: number;
  problem?: string | null;
  protocol: string;
  transport: string;
}

/** `prompter.load`: put a script on the prompter, paused at the top. */
export interface LoadRequest {
  id: string;
  play?: boolean;
}

/** `log.gst`. */
export interface LogGstRequest {
  categories: string;
  duration_secs?: number;
  instance?: string | null;
}

/** What `log.gst` answers with. */
export interface LogGstResult {
  categories: string[];
  duration_secs: number;
}

/** `log.set`. Name an instance or a target, not both. */
export interface LogSetRequest {
  instance?: string | null;
  level: string;
  target?: string | null;
}

/** `prompter.set`: change how the text looks. Only what is named changes. */
export interface LookRequest {
  cue?: number | null;
  line_chars?: number | null;
  margin?: number | null;
  mirror?: boolean | null;
}

/** One LUT the library has. */
export interface LutEntry {
  about?: string;
  group: string;
  name: string;
  size: number;
  title: string;
}

/** `lut.import`: a file on the mixer's machine. */
export interface LutImportRequest {
  name?: string | null;
  path: string;
  title?: string | null;
}

export interface LutImported {
  lut: LutEntry;
}

export interface LutList {
  errors?: string[];
  formats: string[];
  luts: LutEntry[];
  presets: LutPreset[];
}

/** `lut.list`. */
export interface LutListRequest {
  group?: string | null;
}

/** `lut.remove` and `lut.preset.remove`. */
export interface LutNameRequest {
  name: string;
}

/**
 * A saved look: a LUT, how much of it, and a colour correction before it.
 * Anything left out is the filter's default.
 */
export interface LutPreset {
  amount?: number | null;
  brightness?: number | null;
  contrast?: number | null;
  gamma?: number | null;
  hue_shift?: number | null;
  lut?: string | null;
  name: string;
  saturation?: number | null;
  tint?: number | null;
  title?: string;
  warmth?: number | null;
}

export interface LutPreview {
  image: string;
  kind: string;
  name: string;
}

/** `lut.preview`: small pictures of looks, on a source or on a test card. */
export interface LutPreviewRequest {
  amount?: number | null;
  luts?: string[] | null;
  presets?: string[];
  source?: string | null;
  width?: number | null;
}

export interface LutPreviews {
  log_like?: boolean | null;
  original: string;
  previews: LutPreview[];
  source?: string | null;
}

/** `machine.status`'s answer: the box, not one process. */
export interface MachineStatus {
  cores: number;
  cpu_pct?: number | null;
  host_name: string;
  load_average?: number[] | null;
  memory_available_mib?: number | null;
  memory_total_mib?: number | null;
  process_uptime_secs: number;
  uptime_secs?: number | null;
}

/** Which point `replay.mark` sets. */
export type MarkPoint = "in" | "out";

/**
 * `replay.mark`. With `point` it sets an in or an out point; with
 * `seconds` alone it makes a whole event of the last that many seconds.
 */
export interface MarkRequest {
  angle?: string | null;
  name?: string | null;
  point?: MarkPoint | null;
  seconds?: number | null;
}

/** `scene.history.mark`. */
export interface MarkRequest2 {
  label?: string | null;
}

/** A place in a script a person can jump to: a line that starts with `#`. */
export interface Marker {
  name: string;
  row: number;
}

/** A master fader and mute. */
export interface MasterConfig {
  gain?: number;
  muted?: boolean;
}

/** `audio.master.set`. Only what is named moves. */
export interface MasterSetRequest {
  gain?: number | null;
  muted?: boolean | null;
}

/** A rendition that follows a larger source's size, up to a limit. */
export interface MatchSource {
  bitrate_kbps?: number | null;
  max_height: number;
}

/** One tag and how many files have it. */
export interface MediaCount {
  count: number;
  name: string;
}

/** `media.folder.add`: make a folder, and any above it that are missing. */
export interface MediaFolderAddRequest {
  name?: string;
}

/** One folder, as `media.folder.list` answers. */
export interface MediaFolderCount {
  files: number;
  path: string;
  total: number;
}

/** `media.folder.move`: rename a folder, move it into another, or both. */
export interface MediaFolderMoveRequest {
  force?: boolean;
  into?: string | null;
  name?: string;
  to?: string | null;
}

/**
 * `media.folder.remove`: what happens to what is inside is asked for, never
 * assumed. No media file is ever deleted.
 */
export interface MediaFolderRemoveRequest {
  contents?: string | null;
  force?: boolean;
  name?: string;
}

/** The answer to `media.folder.list`. */
export interface MediaFolders {
  folders: MediaFolderCount[];
  tags: MediaCount[];
}

export interface MediaItem {
  audio_codec?: string | null;
  conversion?: ConversionState | null;
  converted_path?: string | null;
  duration_ms?: number | null;
  faststart?: boolean | null;
  folder?: string | null;
  has_audio: boolean;
  has_video: boolean;
  height?: number | null;
  name: string;
  path: string;
  reasons?: string[];
  size_bytes: number;
  tags?: string[];
  video_codec?: string | null;
  web_safe?: boolean;
  width?: number | null;
}

/** `media.list`. Every filter is optional and they all have to match. */
export interface MediaListRequest {
  folder?: string | null;
  query?: string | null;
  subfolders?: boolean;
  tag?: unknown;
}

export interface MediaListing {
  created?: boolean;
  dir: string;
  error?: string | null;
  folders?: string[];
  items: MediaItem[];
}

export interface MediaMove {
  from: string;
  to: string;
}

/**
 * `media.move`: move files into a folder, rename one, or both. The files
 * move on disk; sources that use them are pointed at the new place.
 */
export interface MediaMoveRequest {
  folder?: string | null;
  force?: boolean;
  name?: string | null;
  names?: string[];
  new_name?: string | null;
}

/** What moved, and what was changed to follow it. */
export interface MediaMoved {
  moved: MediaMove[];
  updated?: string[];
}

/**
 * `media.tag`: change the tags of one file or several. Only what is named
 * changes.
 */
export interface MediaTagRequest {
  add_tags?: unknown;
  name?: string | null;
  names?: string[];
  remove_tags?: unknown;
  tags?: unknown;
}

/** One file and its tags, as `media.tag` answers. */
export interface MediaTagged {
  name: string;
  tags: string[];
}

/**
 * `event/meters`: the programme bus and every source, in one message at 10
 * per second, rather than one message per meter as the legacy stream sends.
 */
export interface Meters {
  buses?: Record<string, unknown>;
  program: number[];
  sources: Record<string, unknown>;
}

/**
 * `source.missing`: the ids a scene draws, or none for every source the
 * mixer knows is not running.
 */
export interface MissingRequest {
  ids?: string[];
}

/** One source that is not running, and what would bring it back. */
export interface MissingSource {
  action?: ErrorAction | null;
  error?: string | null;
  id: string;
  name?: string | null;
  restore: boolean;
  type?: string | null;
  why: MissingWhy;
}

/** Why a source is not running. */
export type MissingWhy = "failed" | "not_started" | "removed" | "unknown";

export interface MixerStatus {
  ad?: AdStatus | null;
  audio?: AudioStatus | null;
  backend: BackendInfo;
  multiview: MultiviewStatus;
  outputs: OutputStatus[];
  program?: string | null;
  running_time_ms: number;
  scene?: string | null;
  sources: SourceStatus[];
  uptime_secs: number;
}

export type Mode = "replace" | "merge";

/** `scene.item.move` and `scene.item.copy`. */
export interface MoveItemRequest {
  item: string;
  scene: string;
  to_scene: string;
}

/** `ext.multiview`. Accepts `false` to mean off, or an object. */
export type MultiviewExt = boolean | {
  fps?: number | null;
  width?: number | null;
};

/** `event/multiview.layout`: how to read the binary frames that follow. */
export interface MultiviewLayout {
  cells: CellAssignment[];
  height: number;
  id: number;
  width: number;
}

export interface MultiviewStatus {
  cells: CellAssignment[];
  cols: number;
  enabled: boolean;
  fps: number;
  height: number;
  rows: number;
  width: number;
}

/** `media.convert` and `media.remove` name a file rather than an id. */
export interface NameRequest {
  name: string;
}

export interface NetworkShareRequest {
  enabled: boolean;
}

/**
 * A key as it is made, with its secret. Afterwards only an admin gets the
 * secret again, one key at a time, from `channel.key.reveal`.
 */
export interface NewKey {
  id: string;
  label: string;
  secret: string;
}

export interface NodeInstance {
  detail?: string | null;
  instance: string;
  latency_ms: number;
  state: string;
}

export interface NodeListing {
  listening: boolean;
  nodes: NodeView[];
}

export interface NodeName {
  id: string;
}

export interface NodePlugin {
  name: string;
  provides?: string[];
  version: string;
}

/**
 * What `node.get` reports about one node, and what `node.list` reports about
 * all of them.
 */
export interface NodeView {
  address?: string | null;
  clock_jitter_ms: number;
  clock_offset_ms: number;
  clock_synced: boolean;
  heartbeat_age_ms: number;
  identity?: string | null;
  instances?: NodeInstance[];
  name: string;
  platform?: string | null;
  plugins?: NodePlugin[];
  provides?: string[];
  state: string;
  version?: string | null;
}

/**
 * The OGraf manifest, in the subset this host reads.
 *
 * Everything else the file carries is kept in `rest` and passed on: OGraf is
 * an EBU specification that will grow, and a key this build has not heard of
 * is a key a newer client may want. Dropping it here would make the core the
 * thing that has to be upgraded first.
 */
export interface Ograf {
  description?: string | null;
  id?: string;
  main?: string;
  name?: string;
  schema?: unknown;
  stepCount?: number;
  supportsNonRealTime?: boolean;
  supportsRealTime?: boolean;
  version?: string | null;
}

/** `on_loss` on a source: what to show when it goes down. */
export interface OnLoss {
  after_secs?: number;
  backup: string;
  duration_ms?: number | null;
  return?: ReturnMode;
  return_after_secs?: number;
  transition?: string;
}

/** Where an item came from. */
export type Origin = "shipped" | "agent" | "uploaded";

/** What went wrong the last time this destination tried. */
export interface OutputError {
  detail?: string;
  message: string;
  reason: OutputErrorReason;
}

/** The kinds of failure a client may want to tell apart. */
export type OutputErrorReason = "refused" | "unreachable" | "timed-out" | "not-found" | "rejected" | "closed" | "stalled" | "other";

export type OutputState = "connecting" | "live" | "reconnecting" | "failed" | "stopped";

/** What one output is doing. */
export interface OutputStats {
  cpu_millicores?: number;
  encoder?: string | null;
  id: string;
  kbps?: number;
  reconnects?: number;
  rendition_text?: string;
  state?: string;
  steps?: OutputStep[];
}

export interface OutputStatus {
  error?: OutputError | null;
  has_key: boolean;
  id: string;
  queue_secs: number;
  reconnects: number;
  rendition?: RenditionChoice | null;
  shed?: string | null;
  state: OutputState;
  uri_host: string;
  [key: string]: unknown;
}

/** One step of an output's conversion. */
export interface OutputStep {
  accel?: string | null;
  element?: string | null;
  gpu?: boolean;
  kind: string;
}

/** A sparse change to one item of a referenced scene. */
export interface Override {
  crop?: Crop | null;
  opacity?: number | null;
  params?: unknown;
  transform?: Transform | null;
  visible?: boolean | null;
}

/** Where `source.page.navigate` goes. */
export type PageAction = "back" | "forward" | "reload" | "go";

/** A mouse button. */
export type PageButton = "left" | "middle" | "right";

/** One thing the operator did to the page. */
export type PageEvent = {
  alt?: boolean;
  ctrl?: boolean;
  meta?: boolean;
  shift?: boolean;
  type: "move";
  x: number;
  y: number;
} | {
  alt?: boolean;
  button?: PageButton;
  count?: number;
  ctrl?: boolean;
  meta?: boolean;
  shift?: boolean;
  type: "down";
  x: number;
  y: number;
} | {
  alt?: boolean;
  button?: PageButton;
  count?: number;
  ctrl?: boolean;
  meta?: boolean;
  shift?: boolean;
  type: "up";
  x: number;
  y: number;
} | {
  dx?: number;
  dy?: number;
  type: "wheel";
  x: number;
  y: number;
} | {
  type: "leave";
} | {
  alt?: boolean;
  code: number;
  ctrl?: boolean;
  key?: string | null;
  meta?: boolean;
  shift?: boolean;
  type: "key";
} | {
  text: string;
  type: "text";
};

/** `source.page.input`. */
export interface PageInputRequest {
  events: PageEvent[];
  id: string;
}

/** What `source.page.input` answers with. */
export interface PageInputResult {
  dropped: number;
  id: string;
  sent: number;
}

/** `source.page.navigate`. */
export interface PageNavigateRequest {
  action?: PageAction;
  id: string;
  url?: string | null;
}

/** What `source.page.navigate` answers with. */
export interface PageNavigateResult {
  action: PageAction;
  id: string;
  url: string;
}

/** `scene.params.set`. */
export interface ParamsRequest {
  scene?: string | null;
  values?: Record<string, unknown>;
}

/** What changed in one transaction. */
export interface Patch {
  added?: ProtocolRecord[];
  client_seq?: number | null;
  header?: HeaderChange | null;
  label?: string | null;
  removed?: Id[];
  scope: string;
  seq: number;
  source_client?: string | null;
  updated?: Update[];
}

export interface PathCreateRequest {
  name: string;
  parent: string;
}

/** One folder inside the one listed. */
export interface PathEntry {
  name: string;
  path: string;
  writable: boolean;
}

/** One path `select` would take, with what it picks. */
export interface PathExample {
  example: unknown;
  path: string;
}

export interface PathListRequest {
  path?: string | null;
}

/** What `path.list` and `path.create` answer with. */
export interface PathListing {
  dirs: PathEntry[];
  parent?: string | null;
  path: string;
  roots: PathRoot[];
  truncated: boolean;
  writable: boolean;
}

/** A place the picker may start from. */
export interface PathRoot {
  label: string;
  path: string;
}

/** `feed.pause` and `feed.binding.pause`. */
export interface PauseRequest {
  id: string;
  paused?: boolean;
}

/**
 * What `pipeline.dot` answers with on `/rpc`. The REST route serves the same
 * graph as `text/vnd.graphviz`, so `gmx dot | dot -Tsvg` needs no unwrapping.
 */
export interface PipelineDot {
  dot: string;
  pipeline: string;
}

/**
 * Which pipeline to look at. A source id, an output id, `programme` or
 * `multiview`. `pipeline.list` says what is running.
 */
export interface PipelineRequest {
  name?: string;
}

/** Where an instance runs: core, in-process, sidecar, or node:<name>. */
export type Place = string;

/** One node of a plan, as the page draws it. */
export interface PlanNode {
  cost: Cost;
  encoder?: string | null;
  id: string;
  kind: string;
  reason?: PlanReason | null;
  serves: string[];
  shed?: string | null;
}

/** Why the planner decided what it did. */
export interface PlanReason {
  code: string;
  text: string;
}

/** `rendition.plan`. */
export interface PlanRequest {
  scope?: string | null;
}

export interface PlanTotals {
  cpu_millicores: number;
  devices: Record<string, unknown>;
  egress_kbps: number;
}

/** `rendition.plan`, and the `plan` of `event/rendition.plan`. */
export interface PlanView {
  nodes: PlanNode[];
  totals: PlanTotals;
}

/** `prompter.play`. */
export interface PlayRequest {
  speed?: number | null;
}

/**
 * `replay.play`: load an event, or the last seconds of an angle, into a
 * replay source and play it from the start.
 */
export interface PlayRequest2 {
  angle?: string | null;
  event?: string | null;
  seconds?: number | null;
  source?: string | null;
  speed?: number | null;
  take?: boolean;
  transition?: Transition | null;
}

/** What `replay.play` and `replay.set` answer with. */
export interface PlayStatus {
  angle: string;
  duration_ms: number;
  event?: string | null;
  position_ms: number;
  source: string;
  speed: number;
}

/**
 * The links of an output served as HLS from the control port, each with
 * the output's viewer key on it. A channel's watch link is one too:
 * `/hls/channel/<channel>/<destination>/index.m3u8?key=...`.
 */
export interface Playback {
  access?: string;
  dash_url_path: string;
  master_url_path: string;
  segment_ms?: number | null;
  segments?: string;
  viewers: number;
}

/** The whole of one plugin, for an agent about to use it. */
export interface PluginDescription {
  description: string;
  enabled: boolean;
  hooks: string[];
  instances: InstanceRecord[];
  manifest: unknown;
  name: string;
  problem?: string | null;
  provide_kinds?: Record<string, unknown>;
  provides: string[];
  root: string;
  schemas: Record<string, unknown>;
  skills: Record<string, unknown>;
  source?: string;
  tools: string[];
  trust: string;
  trust_detail: string;
  version: string;
}

export interface PluginListing {
  plugins: PluginRecord[];
  plugins_dir: string;
}

/**
 * Anything that names one plugin.
 *
 * The field is `id` because that is what the REST layer fills in from
 * `/api/v1/plugins/{id}`, and a plugin's id is its name: the namespace of
 * every id it contributes. `name` is accepted as well, for a JSON-RPC caller
 * who wrote the obvious thing.
 */
export interface PluginName {
  id: string;
}

/** One plugin as the core reports it. */
export interface PluginRecord {
  description: string;
  enabled: boolean;
  hooks: string[];
  instances: InstanceRecord[];
  name: string;
  problem?: string | null;
  provide_kinds?: Record<string, unknown>;
  provides: string[];
  root: string;
  source?: string;
  tools: string[];
  trust: string;
  trust_detail: string;
  version: string;
}

export interface PluginRemoved {
  provides: string[];
  removed: string;
  tools: string[];
}

export interface PluginSettings {
  name: string;
  schemas: Record<string, unknown>;
  settings: Record<string, unknown>;
}

/** What `plugin.update` answers with. */
export interface PluginUpdated {
  from: string;
  handshake_ms: number;
  plugin: PluginRecord;
  to: string;
}

/** One client connected to `/rpc`. */
export interface PresenceClient {
  client_id: string;
  device: string;
  label?: string | null;
  scene?: string | null;
  since_ms: number;
  token: string;
  you?: boolean;
}

/** `presence.list`, and the payload of `event/presence.changed`. */
export interface PresenceList {
  clients: PresenceClient[];
}

/** `presence.set`: what this connection tells everybody else about itself. */
export interface PresenceSetRequest {
  label?: string | null;
  scene?: string | null;
}

/** A preset named by id. */
export interface PresetRef {
  preset: string;
}

/** `rendition.presets`. */
export interface PresetsResult {
  presets: RenditionPreset[];
}

/** What `preview.close` answers with. */
export interface PreviewClosed {
  closed: boolean;
  target: string;
}

/** `ext.preview`. Either `"full"`, `false`, or an object. */
export type PreviewExt = string | boolean | {
  fps?: number | null;
  width?: number | null;
};

/** `scene.preview.frame`. */
export interface PreviewFrameRequest {
  width?: number | null;
}

/** `preview.open {target}`. */
export interface PreviewOpenRequest {
  target: string;
}

/** `scene.preview.set`. */
export interface PreviewRequest {
  after_take?: AfterTake | null;
  draft?: string | null;
  scene?: string | null;
}

/** What `preview.open` answers with. */
export interface PreviewSocket {
  path: string;
  target: string;
  transport: string;
}

/** `headend.profile.save` and `headend.profile.remove`. */
export interface ProfileChange {
  channels: string[];
  id: string;
}

/** `headend.profile.remove`. */
export interface ProfileRemoveRequest {
  id: string;
  move_to?: string | null;
}

/** `headend.profile.save`. */
export interface ProfileSaveRequest {
  profile: TranscodeProfile;
}

/**
 * What `program.get` answers with, and what `program.take` returns so that no
 * follow up read is needed.
 */
export interface ProgramState {
  ad?: AdStatus | null;
  missing?: string[];
  on_air?: string | null;
  preview?: string | null;
  previous?: string | null;
  program?: string | null;
  running_time_ms: number;
  scene?: string | null;
}

/** `ext.programme`. `true`, `false`, or an object. */
export type ProgrammeExt = boolean | {
  fps?: number | null;
  width?: number | null;
};

/** `prompter.get`, and the payload of `event/prompter.changed`. */
export interface PrompterState {
  at_ms: number;
  cue: number;
  line_chars: number;
  margin: number;
  markers: Marker[];
  mirror: boolean;
  now_ms: number;
  playing: boolean;
  position: number;
  revision: number;
  rows: number;
  script?: string | null;
  speed: number;
  title?: string | null;
  updated_ms: number;
}

/** Where an encoder is pointed for one protocol. */
export interface PublishAddress {
  example: string;
  protocol: string;
  server: string;
}

/** One scene or one item. */
export interface ProtocolRecord {
  id: Id;
  order: string;
  parent?: Id | null;
}
export type { ProtocolRecord as Record };

/** The file a `file` destination writes: one per time the stream goes live. */
export interface RecordingFile {
  bytes: number;
  duration_ms: number;
  name: string;
  open: boolean;
  path: string;
}

/** One file the import would not take. */
export interface Refused {
  file: string;
  fix: string;
  reason: string;
}

/** One asset an import could not put back. */
export interface Relink {
  asset: Id;
  items: string[];
  path: string;
  reason: string;
}

/** `channel.destination.remove`. */
export interface RemoveDestinationRequest {
  destination: string;
  id: string;
}

export interface RenameSceneRequest {
  color?: string | null;
  name?: string | null;
  scene: string;
}

/** One thing a refused rendition could be instead, as a button. */
export interface RenditionAdvice {
  request: RenditionRequest;
  text: string;
}

/**
 * What an output asks for: a whole request, or a preset by id.
 *
 * A request's `id` is replaced by the output's own id (a ladder's rungs get
 * `<output>-<rung>`), so a client may send any slug there.
 */
export type RenditionChoice = PresetRef | LadderRef | RenditionRequest;

/** `event/rendition.plan`. */
export interface RenditionPlanEvent {
  plan: PlanView;
  scope: string;
}

/** One built in preset. */
export interface RenditionPreset {
  available?: boolean;
  cost?: Cost | null;
  group: string;
  id: string;
  ladder?: RenditionRequest[] | null;
  request: RenditionRequest;
  title: string;
  why?: string | null;
}

/**
 * What one output wants. A field left out means "whatever the source has",
 * so an empty request is a plain copy.
 */
export interface RenditionRequest {
  audio?: AudioWant | null;
  container?: Container;
  id?: string;
  no_audio?: boolean;
  no_video?: boolean;
  video?: VideoWant | null;
}

/** `scene.item.reorder`. */
export interface ReorderRequest {
  after?: string | null;
  before?: string | null;
  draft?: string | null;
  item: string;
  scene: string;
  seq?: number | null;
}

/** The `[replay]` table. With no angles nothing is built. */
export interface ReplayConfig {
  angles?: string[];
  bitrate_kbps?: number;
  seconds?: number;
}

/**
 * One event: a stretch of time between an in point and an out point, the
 * same stretch on every angle.
 */
export interface ReplayEvent {
  angle?: string | null;
  id: string;
  in_ms: number;
  name: string;
  out_ms?: number | null;
}

/**
 * `replay.set`: change the angle or the speed of a replay that is playing,
 * from the frame it is on.
 */
export interface ReplaySetRequest {
  angle?: string | null;
  source?: string | null;
  speed?: number | null;
}

/** `replay.get`: everything about replay on this mixer. */
export interface ReplayStatus {
  angles: AngleStatus[];
  config: ReplayConfig;
  events: ReplayEvent[];
  now_ms: number;
  on: boolean;
}

/** What `project.import` answers with. */
export interface Report {
  changes: Change[];
  dry_run: boolean;
  failed: string[];
  name: string;
  needs_restart: string[];
  page: unknown;
  waiting: string[];
  written_by: string;
}

/** One plugin the collection needs. */
export interface Requirement {
  plugin: string;
  provides: string[];
  versions: string;
}

export type ResponseFormat = "concise" | "detailed";

/** `core.restart`: what happened. */
export interface RestartAnswer {
  how: RestartHow;
  message: string;
  restarting: boolean;
}

/** How a core that exits gets started again. */
export type RestartHow = "supervised" | "none";

/** `core.info.restart`: can this core be restarted from a client. */
export interface RestartInfo {
  how: RestartHow;
  possible: boolean;
}

/** `event/resync`: the client fell behind and the stream has a hole in it. */
export interface Resync {
  dropped: number;
  from_seq: number;
}

/** How the programme goes back to a source that came back. */
export type ReturnMode = "auto" | "manual";

/**
 * What an account may do. The same ladder as a token's scopes, in the words
 * a person picking one for a colleague would use.
 */
export type Role = "view" | "operate" | "admin";

/** One row of a script. */
export interface Row {
  line: number;
  marker?: boolean;
  text: string;
}

/** `prompter.rows`: the script on the prompter, broken into rows. */
export interface RowsAnswer {
  line_chars: number;
  rows: Row[];
  script?: string | null;
  updated_ms: number;
}

/** The RTMP port every channel shares. */
export interface RtmpInfo {
  listening: boolean;
  port: number;
  problem?: string | null;
  urls: string[];
}

/** RTMPS for one channel: off, or on at a port. */
export interface Rtmps {
  enabled: boolean;
  port: number;
}

export interface SaveRequest {
  name: string;
  out?: string | null;
}

/**
 * `replay.save`: write an event, or the whole buffer of one angle, to an
 * MP4 in the media folder without encoding it again.
 */
export interface SaveRequest2 {
  angle?: string | null;
  event?: string | null;
  name?: string | null;
}

/** What `replay.save` answers with once the file is written. */
export interface SaveStatus {
  angle: string;
  bytes: number;
  duration_ms: number;
  name: string;
  path: string;
}

/** `headend.scan`. */
export interface ScanRequest {
  interface?: string | null;
  uri: string;
  wait_ms?: number | null;
}

/** `headend.scan`'s answer. */
export interface ScanResult {
  error?: string | null;
  listened_ms: number;
  programs: ScannedProgram[];
  uri: string;
}

/** One program of the multiplex. */
export interface ScannedProgram {
  channel?: string | null;
  kbps?: number | null;
  name?: string;
  number: number;
  provider?: string;
  scrambled?: boolean;
  streams: string[];
  tracks?: ScannedTrack[];
}

/**
 * One elementary stream of a program, as its PMT names it and its frames
 * show it.
 */
export interface ScannedTrack {
  channels?: number | null;
  codec: string;
  fps?: number | null;
  height?: number | null;
  interlaced?: boolean;
  kind: string;
  lang?: string | null;
  pid?: number | null;
  width?: number | null;
}

/** `scene.list`. */
export interface SceneListing {
  scenes: SceneSummary[];
}

export interface SceneRemoved {
  removed: string;
}

/** Anything that names one scene. */
export interface SceneRequest {
  scene: string;
}

/** What `scene.list` answers with per scene. */
export interface SceneSummary {
  armed: boolean;
  color?: string | null;
  id: Id;
  items: number;
  name: string;
  sources: string[];
}

/** One scene as a command answers with it. */
export interface SceneView {
  canvas: Canvas;
  color?: string | null;
  findings?: Finding[];
  geometry: Geometry[];
  id: Id;
  name: string;
  records: ProtocolRecord[];
}

/**
 * What a token may reach. Ordered: `admin` implies `operate` implies `read`.
 *
 * `Plugin` is the exception and sits below the ladder on purpose. It is what
 * a plugin's own per instance token carries, and it grants exactly one thing:
 * calling that plugin's own tools. It implies no reading and no operating, so
 * a plugin that tries `program.take` is refused with -32002, which is what 04
 * section 8 asks for. Which plugin a token belongs to is `Token::plugin`,
 * beside the scope rather than inside it, so `Scope` stays `Copy` and the
 * method table stays a table of constants.
 */
export type Scope = "plugin" | "read" | "operate" | "admin";

/** One script, as `prompter.script.get` and `prompter.script.save` answer. */
export interface Script {
  id: string;
  text: string;
  title: string;
  updated_ms: number;
}

/** `event/prompter.script.changed`. */
export interface ScriptChanged {
  id: string;
  removed: boolean;
  updated_ms: number;
}

/** `prompter.script.get` and `prompter.script.remove`. */
export interface ScriptIdRequest {
  id: string;
}

/** `prompter.script.list`. */
export interface ScriptList {
  on?: string | null;
  scripts: ScriptSummary[];
}

/** `prompter.script.save`: make a script, or replace one with the same id. */
export interface ScriptSaveRequest {
  id?: string | null;
  text: string;
  title: string;
}

/** One script in `prompter.script.list`, without its text. */
export interface ScriptSummary {
  bytes: number;
  id: string;
  lines: number;
  markers: string[];
  title: string;
  updated_ms: number;
}

/** `plugin.search`. */
export interface SearchRequest {
  term?: string;
}

/** One plugin a marketplace lists. */
export interface SearchResult {
  description: string;
  installed: boolean;
  kinds: string[];
  marketplace: string;
  name: string;
  source: string;
  tier: string;
  version: string;
}

/** What `plugin.search` answers with. */
export interface SearchResults {
  marketplaces: string[];
  results: SearchResult[];
}

/** `source.seek`. */
export interface SeekParams {
  id: string;
  position_ms: number;
}

/** `prompter.seek`: exactly one of these. */
export interface SeekRequest {
  by?: number | null;
  fraction?: number | null;
  marker?: string | null;
  row?: number | null;
  step?: number | null;
}

/** `audio.send.set`: how much of one source goes to one bus. */
export interface SendSetRequest {
  bus: string;
  level: number;
  source: string;
}

/** One signed in browser or device. */
export interface SessionInfo {
  address?: string;
  created: string;
  current?: boolean;
  device?: string;
  expires: string;
  id: string;
  last_seen?: string | null;
  user: string;
}

/** `user.sessions`. */
export interface SessionList {
  sessions: SessionInfo[];
}

/** `core.session_log`. */
export interface SessionLogRequest {
  secs?: number;
}

/** `channel.destination.set`. Change one destination, naming only what moves. */
export interface SetDestinationRequest {
  destination: string;
  enabled?: boolean | null;
  id: string;
  key?: string | null;
  label?: string | null;
  part_ms?: number | null;
  rendition?: RenditionChoice | null;
  server?: string | null;
  stream?: string | null;
  ways?: string[] | null;
}

/** `filter.set`. */
export interface SetFilterRequest {
  id: string;
  params?: Record<string, unknown>;
}

/** `scene.item.set`: a state assignment. Only the keys named move. */
export interface SetItemRequest {
  draft?: string | null;
  duration_ms?: number | null;
  easing?: string | null;
  item: string;
  props: Record<string, unknown>;
  scene: string;
  seq?: number | null;
}

/**
 * `source.on_loss.set`: only what is named changes. A source with no rule
 * yet needs `backup`; every other field has a default.
 */
export interface SetOnLossRequest {
  after_secs?: number | null;
  backup?: string | null;
  duration_ms?: number | null;
  id: string;
  return?: ReturnMode | null;
  return_after_secs?: number | null;
  transition?: string | null;
}

/**
 * `output.set`. Change one destination in place, naming only what moves.
 *
 * The id picks the output and is never changed by this; renaming one is a
 * remove and an add, because the id is what alerts, hooks and the runtime
 * store call it.
 */
export interface SetOutputRequest {
  id: string;
  policy?: string | null;
  queue_secs?: number | null;
  rendition?: Record<string, unknown> | null;
  uri?: string | null;
  [key: string]: unknown;
}

/** `plugin.settings.set`. */
export interface SetSettingsRequest {
  id: string;
  settings?: Record<string, unknown>;
}

/**
 * `source.set`: a full state assignment for one source.
 *
 * Every field is optional and only what is named moves, which is how every
 * other setter in this protocol works. The one that matters here is `place`:
 * it moves a running source between the core, a sidecar and a node.
 *
 * Unknown fields are refused rather than dropped. Serde's default is to
 * ignore what it does not recognise, and a setter that answers 200 to a field
 * it threw away is indistinguishable from one that saved it: the first party
 * drawer sent `uri` here for months and told the operator it was saved.
 */
export interface SetSourceRequest {
  color?: string | null;
  id: string;
  latency_ms?: number | null;
  name?: string | null;
  params?: Record<string, unknown> | null;
  place?: Place | null;
  transport?: BridgeTransport | null;
}

/** The pictures and settings of a virtual set. */
export interface SetSpec {
  background: string;
  foreground?: string | null;
  layout?: string | null;
  settings?: Record<string, unknown>;
}

/** What a setup did, or would do. */
export interface Setup {
  applied: boolean;
  entry?: unknown;
  name: string;
  notes: string[];
  prompt: string;
  scope: SetupScope;
  start: string;
  tool: AgentTool;
  writes: FileWrite[];
}

/** `agent.setup`. */
export interface SetupRequest {
  dir?: string | null;
  dry_run?: boolean;
  env?: Record<string, unknown>;
  scope?: SetupScope;
  tool: AgentTool;
}

/** `setup.start` and `setup.get`: one piece by name. */
export interface SetupRequest2 {
  piece: string;
}

/** For the user, in their home folder, or for one project folder. */
export type SetupScope = "user" | "project";

/** Where a piece stands. */
export type SetupState = "ready" | "missing" | "running" | "failed" | "unavailable";

/** One piece that lives outside the mixer's own program. */
export interface SetupStatus {
  action?: ErrorAction | null;
  detail?: unknown;
  message: string;
  piece: string;
  progress?: number | null;
  state: SetupState;
  title: string;
}

/** How much the reader should care. */
export type Severity = "error" | "warning" | "info";

export type Severity2 = "info" | "warning" | "error" | "critical";

/** Import a file into a new pad, or replace the file of a pad of that name. */
export interface SfxImportRequest {
  bus?: string | null;
  gain_db?: number | null;
  hotkey?: string | null;
  label?: string | null;
  name?: string | null;
  path: string;
}

/** What `sfx.list` answers. */
export interface SfxList {
  formats: string[];
  pads: SfxPad[];
  playing: SfxPlaying[];
}

/** One pad by name. */
export interface SfxNameRequest {
  name: string;
}

/** One pad. */
export interface SfxPad {
  bus?: string | null;
  duration_ms?: number | null;
  file: string;
  gain_db?: number;
  hotkey?: string | null;
  label: string;
  name: string;
}

/** What `sfx.import` and `sfx.set` answer. */
export interface SfxPadReply {
  pad: SfxPad;
}

/** Fire a pad once. */
export interface SfxPlayRequest {
  bus?: string | null;
  gain_db?: number | null;
  name: string;
}

/** One pad that is playing now. */
export interface SfxPlaying {
  bus?: string | null;
  duration_ms: number;
  id: string;
  pad: string;
}

/**
 * Change a pad in place. Only what is named moves; an empty `bus` or
 * `hotkey` clears it.
 */
export interface SfxSetRequest {
  bus?: string | null;
  gain_db?: number | null;
  hotkey?: string | null;
  label?: string | null;
  name: string;
}

/** Stop plays. With neither field, every pad that is playing stops. */
export interface SfxStopRequest {
  id?: string | null;
  name?: string | null;
}

/** What `sfx.stop` answers: the ids of the plays that were cut. */
export interface SfxStopped {
  stopped: string[];
}

/** One thing the governor stopped or slowed, and why. */
export interface ShedNote {
  what: string;
  why: string;
}

/** One show, as `show.list` and `event/show.changed` carry it. */
export interface Show {
  alarms?: AlarmSettings | null;
  closed?: boolean;
  compositing?: boolean;
  cpu_millicores: number;
  error?: string | null;
  health?: Health;
  id: string;
  input?: InputSpec | null;
  memory_mib?: number;
  name: string;
  on_air?: string | null;
  outputs?: Destination[];
  programme_kbps: number;
  restarts?: number;
  state: ShowState;
}

/** One show of `show.add_many`: what `show.add` takes. */
export interface ShowAdd {
  compositing?: boolean | null;
  from?: ShowFrom | null;
  input?: InputSpec | null;
  name: string;
  outputs?: ShowOutputSpec[];
}

/** `show.add_many`. */
export interface ShowAddManyRequest {
  dry_run?: boolean | null;
  shows: ShowAdd[];
}

/** `show.add_many`'s answer. */
export interface ShowAddManyResult {
  added: string[];
  dry_run: boolean;
  plan: BulkPlan;
  refused: ShowRefused[];
}

/** `show.add`. */
export interface ShowAddRequest {
  compositing?: boolean | null;
  from?: ShowFrom | null;
  input?: InputSpec | null;
  name: string;
  outputs?: ShowOutputSpec[];
}

/** `event/show.changed`. */
export interface ShowChanged {
  show: Show;
}

/** `show.close`. */
export interface ShowCloseRequest {
  id: string;
  keep_running?: boolean;
}

/** What a new show starts from. */
export type ShowFrom = string | {
  project: unknown;
};

/** `event/show.health`. */
export interface ShowHealthEvent {
  health: Health;
  id: string;
}

/** `show.list`. */
export interface ShowList {
  current: string;
  shows: Show[];
}

/** `show.output.add`. */
export interface ShowOutputAddRequest {
  enabled?: boolean | null;
  id: string;
  key?: string | null;
  label?: string | null;
  output?: string | null;
  params?: HlsOutputParams;
  platform?: string | null;
  rendition?: RenditionChoice | null;
  uri?: string | null;
}

/** `show.output.remove`. */
export interface ShowOutputRemoveRequest {
  id: string;
  output: string;
}

/** `show.output.set`. Names only what moves. */
export interface ShowOutputSetRequest {
  enabled?: boolean | null;
  id: string;
  key?: string | null;
  label?: string | null;
  output: string;
  params?: HlsOutputParams;
  rendition?: RenditionChoice | null;
  uri?: string | null;
}

/**
 * An output as it is given to a show without compositing: an address, or
 * a platform and a key.
 */
export interface ShowOutputSpec {
  enabled?: boolean | null;
  id?: string | null;
  key?: string | null;
  label?: string | null;
  params?: HlsOutputParams;
  platform?: string | null;
  rendition?: RenditionChoice | null;
  uri?: string | null;
}

/** A show of `show.add_many` that was not made, and why. */
export interface ShowRefused {
  data?: unknown;
  index: number;
  name: string;
  why: string;
}

/** `show.remove_many`. */
export interface ShowRemoveManyRequest {
  ids: string[];
}

/** `show.remove_many`'s answer. */
export interface ShowRemoveManyResult {
  refused: ShowRefused[];
  removed: string[];
}

/** `show.remove`. */
export interface ShowRemoved {
  removed: string;
}

/** `event/show.removed`. */
export interface ShowRemovedEvent {
  id: string;
}

/** `show.rename`. */
export interface ShowRenameRequest {
  id: string;
  name: string;
}

/** `show.set`. Names only what moves. */
export interface ShowSetRequest {
  alarms?: AlarmSettings | null;
  compositing?: boolean | null;
  id: string;
  input?: InputSpec | null;
  name?: string | null;
}

/** `show.set`'s answer: the show, and what a switch of compositing did. */
export interface ShowSetResult {
  alarms?: AlarmSettings | null;
  closed?: boolean;
  compositing?: boolean;
  cpu_millicores: number;
  error?: string | null;
  health?: Health;
  id: string;
  input?: InputSpec | null;
  memory_mib?: number;
  name: string;
  on_air?: string | null;
  outputs?: Destination[];
  programme_kbps: number;
  restarts?: number;
  state: ShowState;
  switch?: SwitchReport | null;
}

/** Where a show is in its life. */
export type ShowState = "starting" | "running" | "stopped" | "failed";

/** One show's numbers, as `show.stats` answers them. */
export interface ShowStats {
  cpu_millicores?: number | null;
  health: Health;
  id: string;
  input?: InputStats | null;
  outputs?: OutputStats[];
  work?: ShowWork;
}

/** `show.stats`'s answer. */
export interface ShowStatsList {
  shows: ShowStats[];
}

/** `show.stats`. */
export interface ShowStatsRequest {
  fields?: string[] | null;
  ids?: string[] | null;
}

/** What a show does to make its outputs, which is what its load pays for. */
export type ShowWork = "mix" | "transcode" | "copy";

export interface SignRequest {
  ip?: string | null;
  output: string;
  ttl_secs?: number | null;
}

export interface SignedLink {
  expires: number;
  master_url_path: string;
}

/** `user.sign_out`. */
export interface SignedOut {
  sessions_ended: number;
}

/** `event/snapshot`: the full state, and where in the stream it sits. */
export interface Snapshot {
  seq: number;
  state: MixerStatus;
}

/**
 * `snapshot.get` on `/rpc` and through MCP. The REST route serves the same
 * bytes raw, because an `<img>` tag cannot read base64 out of JSON.
 */
export interface SnapshotRequest {
  allow_large?: boolean;
  force?: boolean;
  id: string;
  width?: number | null;
}

/** The shape a source's picture is shown at. */
export type SourceAspect = "auto" | "16:9" | "4:3";

/**
 * What a source's audio controls read back as, which is what the audio
 * endpoint answers with.
 *
 * Wider than `SourceAudio` because the fader and the mute apply to every
 * source, while the page and media balance belongs only to a superimposed one.
 * Every number here is read off the elements after the request landed, so a
 * request whose gain was clamped answers with the gain that took effect.
 */
export interface SourceAudioState {
  gain: number;
  media?: number[] | null;
  muted: boolean;
  page?: number | null;
}

/** A source's name, colour and tray folder, as this collection has them. */
export interface SourceMeta {
  color?: string | null;
  group?: string | null;
  name?: string | null;
}

/** A source the import found and did not add, and why. */
export interface SourceNotAdded {
  id: string;
  plugin?: string | null;
  reason: string;
}

/**
 * Where a seekable source has got to, which is what the seek endpoint answers
 * with.
 *
 * Both numbers are read back off the pipeline after the seek has landed, not
 * taken from the request. A seek snaps to a key unit, so the frame an operator
 * asked for and the frame they got are rarely the same millisecond, and a
 * scrubber drawn from the request would sit a little away from the picture.
 */
export interface SourcePositionState {
  duration_ms?: number | null;
  position_ms: number;
}

/** One line of the report: an OBS source and what happened to it. */
export interface SourceReport {
  obs_name: string;
  obs_type: string;
  placements: number;
}

export type SourceState = "connecting" | "live" | "stalled" | "failed";

export interface SourceStatus {
  audio_idle_ms?: number | null;
  backup?: BackupState | null;
  cell?: number | null;
  duration_ms?: number | null;
  gain?: number;
  has_audio: boolean;
  has_video: boolean;
  id: string;
  muted?: boolean;
  name: string;
  on_loss?: OnLoss | null;
  position_ms?: number | null;
  seekable?: boolean;
  state: SourceState;
  uri: string;
  video_idle_ms?: number | null;
  [key: string]: unknown;
}

/**
 * `prompter.speed`: one of `speed` or `by`.
 *
 * Shaped for something that follows the speaker as well as for a person: a
 * plugin listening to the voice sends `speed` as often as it likes, and the
 * screens follow without a jump, since the position carries on from where it
 * was at the moment of the change.
 */
export interface SpeedRequest {
  by?: number | null;
  speed?: number | null;
}

export interface StatsListing {
  instances: InstanceRecord[];
}

export interface StreamAudio {
  channels: number;
  codec: string;
  kbps: number;
  sample_rate: number;
}

export interface StreamVideo {
  codec: string;
  fps: number;
  height: number;
  kbps: number;
  keyframe_ms?: number | null;
  width: number;
}

/** `core.subscribe`: which events, and which expensive streams. */
export interface SubscribeRequest {
  events?: string[];
  ext?: Ext;
  show?: string | null;
}

/** What `core.subscribe` answers with, before the snapshot arrives. */
export interface SubscribeResult {
  client_id?: string | null;
  events: string[];
  ignored_ext: string[];
  seq: number;
}

/** What a switch of compositing did, in `show.set`'s answer. */
export interface SwitchReport {
  compositing: boolean;
  gap_ms?: number | null;
  note?: string;
  outputs: string[];
}

/** One take, as `program.history` reports it. */
export interface TakeRecord {
  at_running_time_ms: number;
  by: string;
  seq: number;
  source?: string | null;
}

/** `program.take`: put a source on programme. */
export interface TakeRequest {
  at_running_time_ms?: number | null;
  scene?: string | null;
  source?: string | null;
  transition?: Transition | null;
}

/** `guest.talkback.set`. */
export interface TalkbackRequest {
  guest?: string | null;
  on: boolean;
  source?: string | null;
}

/** Talkback as it stands. */
export interface TalkbackState {
  held: string[];
  present: boolean;
  source: string;
}

/** `event/tally`. */
export interface Tally {
  sources: Record<string, unknown>;
}

export interface TaskRequest {
  task_id: string;
}

export type TaskState = "running" | "completed" | "failed" | "cancelled";

/** What `task.get` answers with. */
export interface TaskView {
  age_secs: number;
  error?: string | null;
  kind: string;
  poll_interval_ms?: number | null;
  progress?: number | null;
  result?: unknown;
  stage?: string | null;
  state: TaskState;
  task_id: string;
}

/**
 * `ext.telemetry`. Accepts `false` to mean off, `true` for the default rate,
 * or an object naming it.
 */
export type TelemetryExt = boolean | {
  hz?: number | null;
};

/**
 * `template.check`: read a template the way `template.save` and
 * `source.add` would, without writing anything, and say what to fix.
 */
export interface TemplateCheckRequest {
  html?: string | null;
  name?: string | null;
  svg?: string | null;
}

/** The answer to `template.check`. */
export interface TemplateChecked {
  ok: boolean;
  problems: TemplateProblem[];
  template?: TemplateInfo | null;
}

/** A template and its SVG. */
export interface TemplateDoc {
  category?: string | null;
  description: string;
  fields: TemplateField[];
  format?: TemplateFormat;
  height: number;
  html?: string | null;
  name: string;
  opaque?: boolean;
  origin: TemplateOrigin;
  out_ms?: number | null;
  svg: string;
  title: string;
  uri: string;
  width: number;
}

/** One named field of a template. */
export interface TemplateField {
  default: string;
  fit?: number | null;
  label: string;
  name: string;
  type: FieldType;
}

/** The answer to `template.fields`. */
export interface TemplateFields {
  fields: FieldValue[];
  id: string;
  path: string;
  template: string;
}

/** `template.fields`: the fields of a running graphic. */
export interface TemplateFieldsRequest {
  id: string;
}

/** What a template is written in. */
export type TemplateFormat = "svg" | "html";

/** `template.get`. */
export interface TemplateGetRequest {
  name: string;
}

/** One template, as `template.list` and `template.get` describe it. */
export interface TemplateInfo {
  category?: string | null;
  description: string;
  fields: TemplateField[];
  format?: TemplateFormat;
  height: number;
  name: string;
  opaque?: boolean;
  origin: TemplateOrigin;
  out_ms?: number | null;
  title: string;
  uri: string;
  width: number;
}

/** The answer to `template.list`. */
export interface TemplateList {
  errors?: string[];
  templates: TemplateInfo[];
}

/** Where a template comes from. */
export type TemplateOrigin = "pack" | "library";

/** One thing wrong with a template, and what to do about it. */
export interface TemplateProblem {
  fix: string;
  level: string;
  problem: string;
}

/**
 * `template.save`: check an SVG template and write it into the media
 * library.
 */
export interface TemplateSaveRequest {
  html?: string | null;
  name: string;
  replace?: boolean;
  svg?: string;
}

/** The answer to `template.save`. */
export interface TemplateSaved {
  path: string;
  redrawn: string[];
  template: TemplateInfo;
}

/** `program.thumbnail`. */
export interface ThumbnailRequest {
  width?: number | null;
}

/**
 * `core.info.tls`: what the control port answers HTTPS with.
 *
 * Enough for a page to say "open this address, accept the certificate
 * warning once, and check the fingerprint is this one".
 */
export interface TlsInfo {
  authority?: string | null;
  fingerprint: string;
  names?: string[];
  source: string;
  urls: string[];
}

/** `token.create`. */
export interface TokenCreateRequest {
  id?: string | null;
  label?: string | null;
  scope?: Scope;
}

/** What `token.create` answers with. The only time the secret is shown. */
export interface TokenCreated {
  created: string;
  id: string;
  label: string;
  scope: Scope;
  token: string;
}

/**
 * What the calling token is allowed to do, echoed back so a surface can grey
 * out what it cannot reach instead of discovering it at the first refusal.
 */
export interface TokenInfo {
  confirm: string;
  id: string;
  profile: string;
  rehearsal: boolean;
  scopes: string[];
}

/** `token.list`. */
export interface TokenList {
  tokens: DeviceToken[];
}

/** `token.revoke`. */
export interface TokenRevokeRequest {
  id: string;
}

/** What `token.revoke` answers with. */
export interface TokenRevoked {
  revoked: DeviceToken;
}

/**
 * A token's own safety numbers, `[[tokens]] safety = { .. }`.
 *
 * The core's `[safety]` table is the default. A human token may move any of
 * these in either direction; a token marked `agent` may only make them
 * harder, which is enforced in `godwinmix_core::safety`. Held here rather
 * than in the engine because the dispatcher has the token and not the config.
 */
export interface TokenSafety {
  flash_guard?: boolean | null;
  max_takes_per_minute?: number | null;
  min_hold_ms?: number | null;
}

/** `tool.call`. */
export interface ToolCallRequest {
  arguments?: unknown;
  name: string;
  source?: string | null;
}

/** Which sound tracks a rendition converts. */
export type Tracks = "first" | "all";

/**
 * One conversion. `video` and `audio` are a rendition's wants: left out,
 * that half is passed through as it comes, so a profile with neither is a
 * pass through.
 */
export interface TranscodeProfile {
  audio?: AudioWant | null;
  builtin?: boolean;
  id?: string;
  ladder?: VideoWant[];
  name?: string;
  video?: VideoWant | null;
}

/** Where an item sits and how it is sized. */
export interface Transform {
  align?: Align;
  anchor?: Vec2;
  fit?: Fit2;
  frame?: Frame | null;
  position?: Vec2;
  rotation?: number;
  scale?: Vec2;
}

/** A name, or an object. */
export type Transition = string | TransitionRequest;

/** A named transition between two scenes. */
export interface Transition2 {
  duration_ms: number;
  id: Id;
  name: string;
  params?: unknown;
  type: string;
}

/** `program.transitions`: every transition a take may name on this core. */
export interface TransitionCatalogue {
  default_duration_ms: number;
  directions: string[];
  easings: string[];
  edges: string[];
  item_transitions: string[];
  max_duration_ms: number;
  transitions: TransitionEntry[];
}

/** One name a take accepts. */
export interface TransitionEntry {
  duration_ms?: number | null;
  name: string;
  origin: string;
  params?: string[];
  type: string;
}

/** How a take gets there. See docs/reference/transitions.md. */
export interface TransitionRequest {
  duration_ms?: number | null;
  params?: Record<string, unknown>;
  type: string;
}

/**
 * What a surface starts with: the layout, the theme and the gallery mode.
 *
 * Chosen by a preset (`preset.apply`), carried in `core.info` and pushed as
 * `event/ui.changed`. None of it changes what the core does. It exists so the
 * first page a volunteer sees is the one their preset chose rather than the
 * one the last person to use this browser chose. 05 section 3b is where the
 * four gallery modes are defined.
 */
export interface UiDefaults {
  gallery?: string | null;
  layout?: Record<string, unknown>;
  preset?: string | null;
  theme?: string | null;
}

/** What `ui.style.get` and `ui.style.set` answer. */
export interface UiStyle {
  bytes: number;
  css: string;
  href: string;
  max_bytes: number;
  version: number;
}

/** `ui.style.set`. */
export interface UiStyleSetRequest {
  css: string;
}

/** One record as it was and as it is. */
export interface Update {
  after: ProtocolRecord;
  before: ProtocolRecord;
}

/** `plugin.update`. */
export interface UpdatePluginRequest {
  id: string;
  source?: string | null;
}

/** `user.add`. */
export interface UserAddRequest {
  confirm?: ConfirmPolicy;
  name: string;
  password: string;
  role?: Role;
}

/**
 * What `user.add`, `user.update`, `user.reset_password` and `user.remove`
 * answer with.
 */
export interface UserChanged {
  sessions_ended?: number;
  user: UserInfo;
}

/** One account, without its password. */
export interface UserInfo {
  confirm?: ConfirmPolicy;
  created: string;
  disabled?: boolean;
  name: string;
  role: Role;
  safety?: TokenSafety | null;
  sessions?: number;
}

/** `user.list`. */
export interface UserList {
  users: UserInfo[];
}

/** `user.remove` and `user.sessions`. */
export interface UserNameRequest {
  name: string;
}

/** `user.reset_password`. */
export interface UserPasswordRequest {
  name: string;
  password: string;
}

/** `user.sessions` with no name lists everybody's. */
export interface UserSessionsRequest {
  name?: string | null;
}

/** `user.sign_out`: one session by its id, or every session of one user. */
export interface UserSignOutRequest {
  name?: string | null;
  session?: string | null;
}

/** `user.update`: whatever is given changes, the rest stays. */
export interface UserUpdateRequest {
  confirm?: ConfirmPolicy | null;
  disabled?: boolean | null;
  name: string;
  role?: Role | null;
}

export interface ValidateRequest {
  scene?: string | null;
}

/** `scene.validate`. */
export interface Validation {
  findings: Finding[];
  ok: boolean;
}

/** A point or a pair of factors. */
export interface Vec2 {
  x?: number;
  y?: number;
}

export type VideoCodec = "h264" | "h265" | "av1" | "vp8" | "vp9" | "mpeg2" | "prores" | "other";

/** A picture as it is: codec, size, rate, bitrate. */
export interface VideoShape {
  bitrate_kbps: number;
  codec: VideoCodec;
  fps: Fps;
  height: number;
  keyframe_ms: number;
  width: number;
}

/** The video an output wants. Every field left out is taken from the source. */
export interface VideoWant {
  aspect?: SourceAspect | null;
  bframes?: number | null;
  bitrate_kbps?: number | null;
  bitrate_tolerance?: number | null;
  codec?: VideoCodec | null;
  deinterlace?: Deinterlace | null;
  deinterlace_method?: DeinterlaceMethod | null;
  encoder?: EncoderPick | null;
  fit?: Fit | null;
  fps?: Fps | null;
  gpu?: GpuPick | null;
  height?: number | null;
  keyframe_frames?: number | null;
  keyframe_ms?: number | null;
  match_source?: MatchSource | null;
  pad_color?: string | null;
  preset?: string | null;
  width?: number | null;
}

/**
 * `[vitals]`, and what `vitals.set` changes: the thresholds, and whether
 * to keep a mosaic up for the picture alarms while nobody is looking.
 */
export interface VitalsConfig {
  alarms?: boolean;
  black_luma?: number;
  black_ratio?: number;
  black_secs?: number;
  cc_errors?: number;
  freeze_diff?: number;
  freeze_secs?: number;
  loss?: number;
  silence_db?: number;
  silence_secs?: number;
  stall_secs?: number;
  window_secs?: number;
}

/** The ways a watch link offers, read off its address. */
export interface WatchWays {
  part_ms: number;
  segment_ms: number;
  ways: string[];
}

/** Where an item sits on the canvas when it is placed. */
export type Zone = "full" | "lower-third" | "bug" | "top" | "bottom" | "center" | "overlay";

export interface ProgramTookEvent {
  at_running_time_ms?: number;
  duration_ms?: number;
  scene?: string | null;
  source?: string | null;
  transition?: string;
  transition_id?: number;
}

export interface ScenePatchEvent {
  added?: Array<Record<string, unknown>>;
  client_seq?: number | null;
  label?: string | null;
  removed?: string[];
  scope?: "document";
  seq?: number;
  source_client?: string | null;
  updated?: Array<{
    after?: Record<string, unknown>;
    before?: Record<string, unknown>;
  }>;
}

export interface PreviewChangedEvent {
  scene?: string | null;
}

export interface SourceStateEvent {
  detail?: string | null;
  source?: string;
  state?: SourceState;
}

export interface SourceEndedEvent {
  at_end?: "repeat" | "hold" | "leave";
  source?: string;
}

export interface SourceBackupOnEvent {
  backup?: string;
  lost_ms?: number;
  source?: string;
  transition?: string;
}

export interface SourceBackupOffEvent {
  backup?: string;
  reason?: "returned" | "operator" | "cleared" | "backup_down";
  source?: string;
}

export interface SourcePositionEvent {
  duration_ms?: number | null;
  position_ms?: number;
  source?: string;
}

export interface OutputStateEvent {
  output?: string;
  reconnects?: number;
  state?: OutputState;
}

export interface AdbreakChangedEvent {
  ad?: AdStatus | null;
}

export interface UiChangedEvent {
  ui?: UiDefaults;
}

export interface HookBlockedEvent {
  hook: string;
  plugin: string;
  reason: string;
}

export interface MediaChangedEvent {
  conversion?: unknown;
  name?: string;
}

export interface ChannelChangedEvent {
  channel?: Channel;
}

export interface ChannelRemovedEvent {
  id?: string;
}

export interface ChannelRefusedEvent {
  from: string;
  id: string;
  stream: string;
  why: string;
}

export interface AlertEvent {
  action?: ErrorAction;
  message?: string;
  severity?: Severity2;
}

export interface TelemetryEvent {
  black: number;
  freeze: boolean;
  lufs_i?: number | null;
  lufs_s?: number | null;
  shot: number;
  silence: boolean;
  sources: Record<string, unknown>;
  ts: number;
}

export interface SetupChangedEvent {
  setup?: SetupStatus;
}

export interface FeedFailedEvent {
  binding?: string | null;
  error: string;
  failures: number;
  id: string;
}

export interface FeedRecoveredEvent {
  binding?: string | null;
  failures: number;
  id: string;
}

export interface FxAssignedEvent {
  assigned?: FxAssignments;
}

/** The params each method takes, by method name. */
export interface MethodParams {
  "account.change_password": AccountPasswordRequest;
  "account.get": Record<string, never>;
  "adbreak.end": Record<string, never>;
  "adbreak.start": AdBreakRequest;
  "agent.setup": SetupRequest;
  "agent.state": AgentStateRequest;
  "agent.tools": Record<string, never>;
  "audio.bus.add": BusConfig;
  "audio.bus.list": Record<string, never>;
  "audio.bus.remove": BusIdRequest;
  "audio.bus.set": BusSetRequest;
  "audio.cue.set": CueSetRequest;
  "audio.device.list": Record<string, never>;
  "audio.master.set": MasterSetRequest;
  "audio.send.set": SendSetRequest;
  "channel.add": ChannelAddRequest;
  "channel.certificate.generate": CertificateGenerateRequest;
  "channel.certificate.set": CertificateSetRequest;
  "channel.destination.add": AddDestinationRequest;
  "channel.destination.remove": RemoveDestinationRequest;
  "channel.destination.set": SetDestinationRequest;
  "channel.destination.to_output": DestinationToOutputRequest;
  "channel.get": IdRequest;
  "channel.key.add": ChannelKeyAddRequest;
  "channel.key.remove": ChannelKeyRemoveRequest;
  "channel.key.reveal": ChannelKeyRevealRequest;
  "channel.link.add": ChannelLinkAddRequest;
  "channel.link.list": IdRequest;
  "channel.link.remove": ChannelLinkRemoveRequest;
  "channel.link.set": ChannelLinkSetRequest;
  "channel.list": Record<string, never>;
  "channel.remove": IdRequest;
  "channel.set": ChannelSetRequest;
  "channel.thumbnail": ChannelThumbnailRequest;
  "codec.list": Record<string, never>;
  "config.get": ConfigGetRequest;
  "config.reset": ConfigResetRequest;
  "config.schema": Record<string, never>;
  "config.set": ConfigSetRequest;
  "core.api": Record<string, never>;
  "core.doctor": Record<string, never>;
  "core.info": Record<string, never>;
  "core.restart": Record<string, never>;
  "core.session_log": SessionLogRequest;
  "core.shutdown": Record<string, never>;
  "core.startup_report": Record<string, never>;
  "core.status": Record<string, never>;
  "core.subscribe": SubscribeRequest;
  "device.discover": DiscoverRequest;
  "feed.add": FeedAddRequest;
  "feed.binding.add": BindingAddRequest;
  "feed.binding.pause": PauseRequest;
  "feed.binding.remove": FeedIdRequest;
  "feed.binding.set": BindingSetRequest;
  "feed.list": Record<string, never>;
  "feed.pause": PauseRequest;
  "feed.refresh": FeedIdRequest;
  "feed.remove": FeedIdRequest;
  "feed.set": FeedSetRequest;
  "feed.test": FeedTestRequest;
  "filter.add": AddFilterRequest;
  "filter.cutout": Record<string, never>;
  "filter.list": Record<string, never>;
  "filter.remove": FilterIdRequest;
  "filter.set": SetFilterRequest;
  "fx.assign": FxAssignRequest;
  "fx.fire": FxFireRequest;
  "fx.import": FxImportRequest;
  "fx.list": FxListRequest;
  "fx.preview": FxNameRequest;
  "fx.remove": FxNameRequest;
  "fx.set": FxSetRequest;
  "gallery.duplicate": GalleryDuplicateRequest;
  "gallery.edit": GalleryEditRequest;
  "gallery.export": GalleryExportRequest;
  "gallery.import": GalleryImportRequest;
  "gallery.list": GalleryListRequest;
  "gallery.place": GalleryPlaceRequest;
  "gallery.preview": GalleryPreviewRequest;
  "gallery.remove": GalleryIdRequest;
  "gallery.save": GallerySaveRequest;
  "gallery.show": GalleryShowRequest;
  "governor.calibrate": CalibrateRequest;
  "governor.status": Record<string, never>;
  "gpu.rebalance": GpuRebalanceRequest;
  "gpu.status": GpuStatusRequest;
  "guest.invite.create": InviteCreateRequest;
  "guest.invite.link": InviteIdRequest;
  "guest.invite.list": Record<string, never>;
  "guest.invite.revoke": InviteIdRequest;
  "guest.talkback.set": TalkbackRequest;
  "headend.channel.add": ChannelAddRequest2;
  "headend.channel.bulk": ChannelBulkRequest;
  "headend.channel.follow": ChannelNames;
  "headend.channel.list": Record<string, never>;
  "headend.channel.remove": ChannelNames;
  "headend.channel.update": ChannelUpdateRequest;
  "headend.export": Record<string, never>;
  "headend.import": HeadendImportRequest;
  "headend.profile.remove": ProfileRemoveRequest;
  "headend.profile.save": ProfileSaveRequest;
  "headend.scan": ScanRequest;
  "headend.status": Record<string, never>;
  "hls.sign": SignRequest;
  "log.gst": LogGstRequest;
  "log.levels": Record<string, never>;
  "log.set": LogSetRequest;
  "lut.import": LutImportRequest;
  "lut.list": LutListRequest;
  "lut.preset.remove": LutNameRequest;
  "lut.preset.save": LutPreset;
  "lut.preview": LutPreviewRequest;
  "lut.remove": LutNameRequest;
  "machine.status": Record<string, never>;
  "media.convert": NameRequest;
  "media.folder.add": MediaFolderAddRequest;
  "media.folder.list": Record<string, never>;
  "media.folder.move": MediaFolderMoveRequest;
  "media.folder.remove": MediaFolderRemoveRequest;
  "media.list": MediaListRequest;
  "media.move": MediaMoveRequest;
  "media.remove": NameRequest;
  "media.tag": MediaTagRequest;
  "media.upload": Record<string, never>;
  "network.share": NetworkShareRequest;
  "node.discover": DiscoverRequest2;
  "node.enrol": EnrolRequest;
  "node.get": NodeName;
  "node.list": Record<string, never>;
  "node.remove": NodeName;
  "output.add": AddOutputRequest;
  "output.get": IdRequest;
  "output.list": Record<string, never>;
  "output.reconnect": IdRequest;
  "output.remove": IdRequest;
  "output.set": SetOutputRequest;
  "output.start": IdRequest;
  "output.stop": IdRequest;
  "path.create": PathCreateRequest;
  "path.list": PathListRequest;
  "pipeline.clock": Record<string, never>;
  "pipeline.dot": PipelineRequest;
  "pipeline.latency": PipelineRequest;
  "pipeline.list": Record<string, never>;
  "pipeline.queues": PipelineRequest;
  "plugin.add": AddPluginRequest;
  "plugin.describe": PluginName;
  "plugin.disable": PluginName;
  "plugin.enable": PluginName;
  "plugin.gallery": GalleryRequest;
  "plugin.list": Record<string, never>;
  "plugin.reload": PluginName;
  "plugin.remove": PluginName;
  "plugin.search": SearchRequest;
  "plugin.settings.get": PluginName;
  "plugin.settings.set": SetSettingsRequest;
  "plugin.stats": Record<string, never>;
  "plugin.update": UpdatePluginRequest;
  "presence.list": Record<string, never>;
  "presence.set": PresenceSetRequest;
  "preset.apply": ApplyRequest;
  "preset.list": Record<string, never>;
  "preset.save": SaveRequest;
  "preview.close": PreviewOpenRequest;
  "preview.open": PreviewOpenRequest;
  "program.get": Record<string, never>;
  "program.golive": GoLiveRequest;
  "program.history": HistoryRequest;
  "program.key.list": Record<string, never>;
  "program.key.set": KeySetRequest;
  "program.revert": Record<string, never>;
  "program.take": TakeRequest;
  "program.thumbnail": ThumbnailRequest;
  "program.transitions": Record<string, never>;
  "project.export": ExportRequest;
  "project.import": ImportRequest;
  "prompter.get": Record<string, never>;
  "prompter.load": LoadRequest;
  "prompter.pause": Record<string, never>;
  "prompter.play": PlayRequest;
  "prompter.rows": Record<string, never>;
  "prompter.script.get": ScriptIdRequest;
  "prompter.script.list": Record<string, never>;
  "prompter.script.remove": ScriptIdRequest;
  "prompter.script.save": ScriptSaveRequest;
  "prompter.seek": SeekRequest;
  "prompter.set": LookRequest;
  "prompter.speed": SpeedRequest;
  "rendition.plan": PlanRequest;
  "rendition.presets": Record<string, never>;
  "replay.event.delete": EventIdRequest;
  "replay.event.list": Record<string, never>;
  "replay.event.rename": EventRenameRequest;
  "replay.get": Record<string, never>;
  "replay.mark": MarkRequest;
  "replay.play": PlayRequest2;
  "replay.save": SaveRequest2;
  "replay.set": ReplaySetRequest;
  "replay.start": ReplayConfig;
  "replay.stop": Record<string, never>;
  "scene.add": AddSceneRequest;
  "scene.apply_graphic": ApplyGraphicRequest;
  "scene.apply_layout": ApplyLayoutRequest;
  "scene.create_from": CreateFromRequest;
  "scene.duplicate": DuplicateSceneRequest;
  "scene.edit.apply": ApplyDraftRequest;
  "scene.edit.begin": EditBeginRequest;
  "scene.edit.discard": DraftRequest;
  "scene.export": ExportRequest2;
  "scene.get": SceneRequest;
  "scene.graphic.list": Record<string, never>;
  "scene.history.mark": MarkRequest2;
  "scene.import": ImportRequest2;
  "scene.import.obs": ImportObsRequest;
  "scene.item.add": AddItemRequest;
  "scene.item.align": ItemsRequest;
  "scene.item.arrange_grid": ItemsRequest;
  "scene.item.bind": BindRequest;
  "scene.item.copy": MoveItemRequest;
  "scene.item.cover_canvas": ItemsRequest;
  "scene.item.distribute": ItemsRequest;
  "scene.item.filter.add": AddItemFilterRequest;
  "scene.item.filter.remove": ItemFilterRequest;
  "scene.item.filter.set": ItemFilterRequest;
  "scene.item.fit_to_canvas": ItemsRequest;
  "scene.item.group": ItemsRequest;
  "scene.item.match_size": ItemsRequest;
  "scene.item.move": MoveItemRequest;
  "scene.item.remove": ItemRequest;
  "scene.item.reorder": ReorderRequest;
  "scene.item.schema": ItemSchemaRequest;
  "scene.item.set": SetItemRequest;
  "scene.item.ungroup": ItemRequest;
  "scene.layout.copy": SceneRequest;
  "scene.layout.list": Record<string, never>;
  "scene.layout.paste": LayoutClipboardRequest;
  "scene.list": Record<string, never>;
  "scene.params.get": Record<string, never>;
  "scene.params.set": ParamsRequest;
  "scene.preview.frame": PreviewFrameRequest;
  "scene.preview.set": PreviewRequest;
  "scene.redo": HistoryRequest2;
  "scene.remove": SceneRequest;
  "scene.rename": RenameSceneRequest;
  "scene.transaction.abort": Record<string, never>;
  "scene.transaction.begin": Record<string, never>;
  "scene.transaction.commit": Record<string, never>;
  "scene.undo": HistoryRequest2;
  "scene.validate": ValidateRequest;
  "setup.get": SetupRequest2;
  "setup.list": Record<string, never>;
  "setup.start": SetupRequest2;
  "sfx.import": SfxImportRequest;
  "sfx.list": Record<string, never>;
  "sfx.play": SfxPlayRequest;
  "sfx.remove": SfxNameRequest;
  "sfx.set": SfxSetRequest;
  "sfx.stop": SfxStopRequest;
  "show.add": ShowAddRequest;
  "show.add_many": ShowAddManyRequest;
  "show.close": ShowCloseRequest;
  "show.list": Record<string, never>;
  "show.open": IdRequest;
  "show.output.add": ShowOutputAddRequest;
  "show.output.remove": ShowOutputRemoveRequest;
  "show.output.set": ShowOutputSetRequest;
  "show.remove": IdRequest;
  "show.remove_many": ShowRemoveManyRequest;
  "show.rename": ShowRenameRequest;
  "show.set": ShowSetRequest;
  "show.start": IdRequest;
  "show.stats": ShowStatsRequest;
  "show.stop": IdRequest;
  "snapshot.get": SnapshotRequest;
  "source.add": AddSourceRequest;
  "source.audio.set": AudioSetParams;
  "source.backup.return": BackupRequest;
  "source.backup.stay": BackupRequest;
  "source.duplicate": DuplicateSourceRequest;
  "source.get": IdRequest;
  "source.group": GroupSourcesRequest;
  "source.key_color": KeyColorRequest;
  "source.list": Record<string, never>;
  "source.missing": MissingRequest;
  "source.on_loss.clear": IdRequest;
  "source.on_loss.set": SetOnLossRequest;
  "source.page.input": PageInputRequest;
  "source.page.navigate": PageNavigateRequest;
  "source.remove": IdRequest;
  "source.restart": IdRequest;
  "source.restore": IdRequest;
  "source.seek": SeekParams;
  "source.set": SetSourceRequest;
  "task.cancel": TaskRequest;
  "task.get": TaskRequest;
  "task.list": Record<string, never>;
  "template.check": TemplateCheckRequest;
  "template.fields": TemplateFieldsRequest;
  "template.get": TemplateGetRequest;
  "template.list": Record<string, never>;
  "template.save": TemplateSaveRequest;
  "token.create": TokenCreateRequest;
  "token.list": Record<string, never>;
  "token.revoke": TokenRevokeRequest;
  "tool.call": ToolCallRequest;
  "ui.style.get": Record<string, never>;
  "ui.style.set": UiStyleSetRequest;
  "user.add": UserAddRequest;
  "user.list": Record<string, never>;
  "user.remove": UserNameRequest;
  "user.reset_password": UserPasswordRequest;
  "user.sessions": UserSessionsRequest;
  "user.sign_out": UserSignOutRequest;
  "user.update": UserUpdateRequest;
  "vitals.get": Record<string, never>;
  "vitals.set": VitalsConfig;
}

/** What each method answers with, by method name. */
export interface MethodResults {
  "account.change_password": SignedOut;
  "account.get": AccountInfo;
  "adbreak.end": Record<string, unknown>;
  "adbreak.start": Record<string, unknown>;
  "agent.setup": Setup;
  "agent.state": Record<string, unknown>;
  "agent.tools": Detected[];
  "audio.bus.add": BusStatus;
  "audio.bus.list": AudioStatus;
  "audio.bus.remove": BusIdRequest;
  "audio.bus.set": BusStatus;
  "audio.cue.set": AudioStatus;
  "audio.device.list": AudioDeviceList;
  "audio.master.set": MasterConfig;
  "audio.send.set": BusStatus;
  "channel.add": ChannelAdded;
  "channel.certificate.generate": CertificateInfo;
  "channel.certificate.set": CertificateInfo;
  "channel.destination.add": Record<string, unknown>;
  "channel.destination.remove": Record<string, unknown>;
  "channel.destination.set": Record<string, unknown>;
  "channel.destination.to_output": Record<string, unknown>;
  "channel.get": Channel;
  "channel.key.add": KeyAdded;
  "channel.key.remove": Channel;
  "channel.key.reveal": KeyRevealed;
  "channel.link.add": ChannelLinks;
  "channel.link.list": ChannelLinks;
  "channel.link.remove": ChannelLinks;
  "channel.link.set": ChannelLinks;
  "channel.list": ChannelList;
  "channel.remove": ChannelRemoved;
  "channel.set": Channel;
  "channel.thumbnail": Record<string, unknown>;
  "codec.list": Record<string, unknown>;
  "config.get": ConfigGetResult;
  "config.reset": ConfigSetResult;
  "config.schema": Record<string, unknown>;
  "config.set": ConfigSetResult;
  "core.api": Record<string, unknown>;
  "core.doctor": Record<string, unknown>;
  "core.info": CoreInfo;
  "core.restart": RestartAnswer;
  "core.session_log": Record<string, unknown>;
  "core.shutdown": Record<string, unknown>;
  "core.startup_report": Record<string, unknown>;
  "core.status": MixerStatus;
  "core.subscribe": SubscribeResult;
  "device.discover": Record<string, unknown>;
  "feed.add": FeedStatus;
  "feed.binding.add": BindingStatus;
  "feed.binding.pause": BindingStatus;
  "feed.binding.remove": Record<string, unknown>;
  "feed.binding.set": BindingStatus;
  "feed.list": FeedList;
  "feed.pause": FeedStatus;
  "feed.refresh": FeedStatus;
  "feed.remove": Record<string, unknown>;
  "feed.set": FeedStatus;
  "feed.test": FeedTestResult;
  "filter.add": FilterRecord;
  "filter.cutout": CutoutReadiness;
  "filter.list": FilterListing;
  "filter.remove": FilterRemoved;
  "filter.set": FilterRecord;
  "fx.assign": FxAssignments;
  "fx.fire": FxFired;
  "fx.import": FxImported;
  "fx.list": FxList;
  "fx.preview": FxPreview;
  "fx.remove": Record<string, unknown>;
  "fx.set": FxEntry;
  "gallery.duplicate": GallerySaved;
  "gallery.edit": GallerySaved;
  "gallery.export": GalleryExported;
  "gallery.import": GalleryImported;
  "gallery.list": GalleryList;
  "gallery.place": GalleryPlaced;
  "gallery.preview": GalleryPreview;
  "gallery.remove": Record<string, unknown>;
  "gallery.save": GallerySaved;
  "gallery.show": GalleryShown;
  "governor.calibrate": CalibrateResult;
  "governor.status": GovernorStatus;
  "gpu.rebalance": GpuRebalance;
  "gpu.status": GpuStatus;
  "guest.invite.create": InviteCreated;
  "guest.invite.link": InviteLink;
  "guest.invite.list": GuestList;
  "guest.invite.revoke": InviteRevoked;
  "guest.talkback.set": GuestList;
  "headend.channel.add": ChannelChange;
  "headend.channel.bulk": ChannelChange;
  "headend.channel.follow": ChannelChange;
  "headend.channel.list": HeadendSetup;
  "headend.channel.remove": ChannelChange;
  "headend.channel.update": ChannelChange;
  "headend.export": HeadendExport;
  "headend.import": HeadendImportReport;
  "headend.profile.remove": ProfileChange;
  "headend.profile.save": ProfileChange;
  "headend.scan": ScanResult;
  "headend.status": HeadendStatus;
  "hls.sign": SignedLink;
  "log.gst": LogGstResult;
  "log.levels": Record<string, unknown>;
  "log.set": Record<string, unknown>;
  "lut.import": LutImported;
  "lut.list": LutList;
  "lut.preset.remove": Record<string, unknown>;
  "lut.preset.save": LutPreset;
  "lut.preview": LutPreviews;
  "lut.remove": Record<string, unknown>;
  "machine.status": MachineStatus;
  "media.convert": ConversionState;
  "media.folder.add": Record<string, unknown>;
  "media.folder.list": MediaFolders;
  "media.folder.move": MediaMoved;
  "media.folder.remove": MediaMoved;
  "media.list": MediaListing;
  "media.move": MediaMoved;
  "media.remove": Record<string, unknown>;
  "media.tag": MediaTagged[];
  "media.upload": Record<string, unknown>;
  "network.share": RestartAnswer;
  "node.discover": DiscoverAnswer;
  "node.enrol": Record<string, unknown>;
  "node.get": NodeView;
  "node.list": NodeListing;
  "node.remove": Record<string, unknown>;
  "output.add": OutputStatus;
  "output.get": OutputStatus;
  "output.list": OutputStatus[];
  "output.reconnect": OutputStatus;
  "output.remove": Record<string, unknown>;
  "output.set": OutputStatus;
  "output.start": OutputStatus;
  "output.stop": OutputStatus;
  "path.create": PathListing;
  "path.list": PathListing;
  "pipeline.clock": Record<string, unknown>;
  "pipeline.dot": PipelineDot;
  "pipeline.latency": Record<string, unknown>;
  "pipeline.list": Record<string, unknown>;
  "pipeline.queues": Record<string, unknown>;
  "plugin.add": PluginRecord;
  "plugin.describe": PluginDescription;
  "plugin.disable": PluginRecord;
  "plugin.enable": PluginRecord;
  "plugin.gallery": Gallery;
  "plugin.list": PluginListing;
  "plugin.reload": PluginRecord;
  "plugin.remove": PluginRemoved;
  "plugin.search": SearchResults;
  "plugin.settings.get": PluginSettings;
  "plugin.settings.set": PluginSettings;
  "plugin.stats": StatsListing;
  "plugin.update": PluginUpdated;
  "presence.list": PresenceList;
  "presence.set": PresenceList;
  "preset.apply": ApplyResult;
  "preset.list": Record<string, unknown>;
  "preset.save": Record<string, unknown>;
  "preview.close": PreviewClosed;
  "preview.open": PreviewSocket;
  "program.get": ProgramState;
  "program.golive": GoLiveResult;
  "program.history": TakeRecord[];
  "program.key.list": KeyListing;
  "program.key.set": KeyListing;
  "program.revert": ProgramState;
  "program.take": ProgramState;
  "program.thumbnail": Record<string, unknown>;
  "program.transitions": TransitionCatalogue;
  "project.export": Record<string, unknown>;
  "project.import": Report;
  "prompter.get": PrompterState;
  "prompter.load": PrompterState;
  "prompter.pause": PrompterState;
  "prompter.play": PrompterState;
  "prompter.rows": RowsAnswer;
  "prompter.script.get": Script;
  "prompter.script.list": ScriptList;
  "prompter.script.remove": ScriptChanged;
  "prompter.script.save": Script;
  "prompter.seek": PrompterState;
  "prompter.set": PrompterState;
  "prompter.speed": PrompterState;
  "rendition.plan": PlanView;
  "rendition.presets": PresetsResult;
  "replay.event.delete": EventIdRequest;
  "replay.event.list": EventList;
  "replay.event.rename": ReplayEvent;
  "replay.get": ReplayStatus;
  "replay.mark": ReplayEvent;
  "replay.play": PlayStatus;
  "replay.save": SaveStatus;
  "replay.set": PlayStatus;
  "replay.start": ReplayStatus;
  "replay.stop": ReplayStatus;
  "scene.add": SceneView;
  "scene.apply_graphic": Record<string, unknown>;
  "scene.apply_layout": Record<string, unknown>;
  "scene.create_from": CreateFromAnswer;
  "scene.duplicate": SceneView;
  "scene.edit.apply": Record<string, unknown>;
  "scene.edit.begin": DraftRecord;
  "scene.edit.discard": Record<string, unknown>;
  "scene.export": Record<string, unknown>;
  "scene.get": SceneView;
  "scene.graphic.list": GraphicListing;
  "scene.history.mark": Record<string, unknown>;
  "scene.import": ImportedReport;
  "scene.import.obs": ImportReport;
  "scene.item.add": Record<string, unknown>;
  "scene.item.align": Record<string, unknown>;
  "scene.item.arrange_grid": Record<string, unknown>;
  "scene.item.bind": Record<string, unknown>;
  "scene.item.copy": Record<string, unknown>;
  "scene.item.cover_canvas": Record<string, unknown>;
  "scene.item.distribute": Record<string, unknown>;
  "scene.item.filter.add": Record<string, unknown>;
  "scene.item.filter.remove": Record<string, unknown>;
  "scene.item.filter.set": Record<string, unknown>;
  "scene.item.fit_to_canvas": Record<string, unknown>;
  "scene.item.group": Record<string, unknown>;
  "scene.item.match_size": Record<string, unknown>;
  "scene.item.move": Record<string, unknown>;
  "scene.item.remove": Record<string, unknown>;
  "scene.item.reorder": Record<string, unknown>;
  "scene.item.schema": Record<string, unknown>;
  "scene.item.set": Record<string, unknown>;
  "scene.item.ungroup": Record<string, unknown>;
  "scene.layout.copy": Layout;
  "scene.layout.list": LayoutListing;
  "scene.layout.paste": Record<string, unknown>;
  "scene.list": SceneListing;
  "scene.params.get": Record<string, unknown>;
  "scene.params.set": Record<string, unknown>;
  "scene.preview.frame": Record<string, unknown>;
  "scene.preview.set": Record<string, unknown>;
  "scene.redo": HistoryStep;
  "scene.remove": SceneRemoved;
  "scene.rename": SceneView;
  "scene.transaction.abort": Record<string, unknown>;
  "scene.transaction.begin": Record<string, unknown>;
  "scene.transaction.commit": Record<string, unknown>;
  "scene.undo": HistoryStep;
  "scene.validate": Validation;
  "setup.get": SetupStatus;
  "setup.list": SetupStatus[];
  "setup.start": SetupStatus;
  "sfx.import": SfxPadReply;
  "sfx.list": SfxList;
  "sfx.play": SfxPlaying;
  "sfx.remove": SfxPadReply;
  "sfx.set": SfxPadReply;
  "sfx.stop": SfxStopped;
  "show.add": Show;
  "show.add_many": ShowAddManyResult;
  "show.close": Show;
  "show.list": ShowList;
  "show.open": Show;
  "show.output.add": Show;
  "show.output.remove": Show;
  "show.output.set": Show;
  "show.remove": ShowRemoved;
  "show.remove_many": ShowRemoveManyResult;
  "show.rename": Show;
  "show.set": ShowSetResult;
  "show.start": Show;
  "show.stats": ShowStatsList;
  "show.stop": Show;
  "snapshot.get": Record<string, unknown>;
  "source.add": SourceStatus;
  "source.audio.set": SourceAudioState;
  "source.backup.return": SourceStatus;
  "source.backup.stay": SourceStatus;
  "source.duplicate": SourceStatus;
  "source.get": SourceStatus;
  "source.group": Record<string, unknown>;
  "source.key_color": KeyColor;
  "source.list": SourceStatus[];
  "source.missing": MissingSource[];
  "source.on_loss.clear": SourceStatus;
  "source.on_loss.set": SourceStatus;
  "source.page.input": PageInputResult;
  "source.page.navigate": PageNavigateResult;
  "source.remove": Record<string, unknown>;
  "source.restart": SourceStatus;
  "source.restore": SourceStatus;
  "source.seek": SourcePositionState;
  "source.set": SourceStatus;
  "task.cancel": Record<string, unknown>;
  "task.get": TaskView;
  "task.list": TaskView[];
  "template.check": TemplateChecked;
  "template.fields": TemplateFields;
  "template.get": TemplateDoc;
  "template.list": TemplateList;
  "template.save": TemplateSaved;
  "token.create": TokenCreated;
  "token.list": TokenList;
  "token.revoke": TokenRevoked;
  "tool.call": Record<string, unknown>;
  "ui.style.get": UiStyle;
  "ui.style.set": UiStyle;
  "user.add": UserChanged;
  "user.list": UserList;
  "user.remove": UserChanged;
  "user.reset_password": UserChanged;
  "user.sessions": SessionList;
  "user.sign_out": SignedOut;
  "user.update": UserChanged;
  "vitals.get": Record<string, unknown>;
  "vitals.set": Record<string, unknown>;
}

export type MethodName = keyof MethodParams;

/** The payload of each event, by the name after `event/`. */
export interface EventPayloads {
  "snapshot": Snapshot;
  "program.took": ProgramTookEvent;
  "scene.patch": ScenePatchEvent;
  "preview.changed": PreviewChangedEvent;
  "source.state": SourceStateEvent;
  "source.ended": SourceEndedEvent;
  "source.backup.on": SourceBackupOnEvent;
  "source.backup.off": SourceBackupOffEvent;
  "source.position": SourcePositionEvent;
  "output.state": OutputStateEvent;
  "adbreak.changed": AdbreakChangedEvent;
  "ui.changed": UiChangedEvent;
  "hook.blocked": HookBlockedEvent;
  "media.changed": MediaChangedEvent;
  "channel.changed": ChannelChangedEvent;
  "channel.removed": ChannelRemovedEvent;
  "channel.refused": ChannelRefusedEvent;
  "meters": Meters;
  "tally": Tally;
  "alert": AlertEvent;
  "telemetry": TelemetryEvent;
  "agent.state": Record<string, unknown>;
  "multiview.layout": MultiviewLayout;
  "multiview.frame": Uint8Array;
  "preview.frame": Uint8Array;
  "programme.frame": Uint8Array;
  "setup.changed": SetupChangedEvent;
  "resync": Resync;
  "flush": Flush;
  "rendition.plan": RenditionPlanEvent;
  "governor.shed": ShedNote;
  "show.changed": ShowChanged;
  "show.removed": ShowRemovedEvent;
  "show.health": ShowHealthEvent;
  "feed.failed": FeedFailedEvent;
  "feed.recovered": FeedRecoveredEvent;
  "presence.changed": PresenceList;
  "prompter.changed": PrompterState;
  "prompter.script.changed": ScriptChanged;
  "guest.changed": GuestList;
  "fx.assigned": FxAssignedEvent;
  "health": HealthEvent;
}

export type EventName = keyof EventPayloads;

/** What a method is, for a UI that builds its own buttons or its own REST calls. */
export interface MethodInfo {
  name: MethodName;
  summary: string;
  scope: string;
  mutating: boolean;
  destructive: boolean;
  rest?: { method: string; path: string };
}

export const METHODS: readonly MethodInfo[] = [
  { name: "account.change_password", summary: "Change the signed in person's own password, given the current one. Every other session of theirs ends; this one stays signed in. A token has no password and is refused.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/account/change_password" } },
  { name: "account.get", summary: "Who this call is signed in as: the account and its role for a sign in, or that it is a token. Also whether this mixer has accounts at all.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/account" } },
  { name: "adbreak.end", summary: "Cut a running ad short, or disarm one that is scheduled.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/adbreak/end" } },
  { name: "adbreak.start", summary: "Interrupt the programme with a clip, then rejoin live when it ends.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/adbreak/start" } },
  { name: "agent.setup", summary: "Set an AI agent tool up to use this mixer: its MCP config gets one entry, godwinmix, that runs this mixer's own executable, and its skills folder gets the GodwinMix skills. Other entries are kept and a changed file is copied aside first. dry_run answers every file it would write. The answer says how to start the tool and a first thing to ask it.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/agent/setup" } },
  { name: "agent.state", summary: "The compact document written for agents: the programme, each source's state and a motion score saying how much its picture is changing.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/agent/state" } },
  { name: "agent.tools", summary: "The AI agent tools this mixer can set up, the ones installed on its machine first, each with what was found: a command on PATH or a config folder.", scope: "admin", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/agent/tools" } },
  { name: "audio.bus.add", summary: "Add a bus beside the programme mix, live. Nothing is built for buses until the first one.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/audio/bus/add" } },
  { name: "audio.bus.list", summary: "The programme master, every bus with its sends, and the sources marked cue.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/audio/bus/list" } },
  { name: "audio.bus.remove", summary: "Take a bus out, live. Refused while an output takes its sound from it.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/audio/bus/remove" } },
  { name: "audio.bus.set", summary: "Change a bus in place: its name, master, mute, the source a mix minus leaves out, or its sound card.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/audio/bus/set" } },
  { name: "audio.cue.set", summary: "Mark or clear a source for the cue bus. `solo` clears every other mark first.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/audio/cue/set" } },
  { name: "audio.device.list", summary: "The sound outputs on the mixer's machine that a bus can play on.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/audio/device/list" } },
  { name: "audio.master.set", summary: "Move the programme's master fader or mute. Only what is named moves.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/audio/master/set" } },
  { name: "audio.send.set", summary: "Set how much of one source goes to one bus. 0 takes it off the bus.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/audio/send/set" } },
  { name: "channel.add", summary: "Make a channel and its first key, which is in this answer. channel.key.reveal reads it again later. `feed` says what gives it its picture: {\"kind\": \"programme\"} for this mixer's programme, {\"kind\": \"pull\", \"url\": ...} for a stream it pulls, or an encoder publishing to it when left out.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels" } },
  { name: "channel.certificate.generate", summary: "Make a self signed certificate for RTMPS, for this machine's addresses unless names are given. Encoders must be told to accept it; one from a certificate authority needs no such step.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/certificate/generate" } },
  { name: "channel.certificate.set", summary: "Give RTMPS a certificate: the PEM of the certificate (and its chain) and of its private key, as a certificate authority issued them. Checked before it is kept; the key is sealed and never read back.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/certificate/set" } },
  { name: "channel.destination.add", summary: "Send a channel's stream on to YouTube, Facebook, Twitch, an RTMP server or an SRT receiver as it arrives. Nothing is decoded or encoded. The key is write only.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/destination/add" } },
  { name: "channel.destination.remove", summary: "Stop sending a channel's stream to one destination and forget it. The publisher and the other destinations are not touched.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/channels/{id}/destination/remove" } },
  { name: "channel.destination.set", summary: "Change one of a channel's destinations, naming only what moves: a new key, another server, which stream it sends, on or off. A key left out is kept.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/destination" } },
  { name: "channel.destination.to_output", summary: "Send the programme where one of a channel's destinations points, with its key and              format, as a new output. The key is read inside the core and never sent back.              `remove` (on unless false) takes the destination off the channel.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/destination/to_output" } },
  { name: "channel.get", summary: "One channel.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/channels/{id}" } },
  { name: "channel.key.add", summary: "Make another key for a channel, to give to one more person or encoder. The key is in this answer, and channel.key.reveal reads it again later.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/key/add" } },
  { name: "channel.key.remove", summary: "Take one key back. A publisher on air with it is cut off and the next one is turned away; the other keys are untouched.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/channels/{id}/key/remove" } },
  { name: "channel.key.reveal", summary: "Read one key of a channel back, to give it to an encoder again. Admin only; a list shows only the last four characters. Each read is logged with who asked, never with the key.", scope: "admin", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/key/reveal" } },
  { name: "channel.link.add", summary: "Add a link viewers can click on the channel's watch page: a label and an http or https address, shown at once unless `shown` is false, `below` the player or `over` it. Twelve at most on a channel.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/link/add" } },
  { name: "channel.link.list", summary: "A channel's viewer links, shown or hidden, in the order a viewer sees them.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/link/list" } },
  { name: "channel.link.remove", summary: "Take a viewer link off a channel for good. To take it off the page for now, set `shown` false with channel.link.set instead.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/channels/{id}/link/remove" } },
  { name: "channel.link.set", summary: "Change a viewer link's label, address or place, or show or hide it with `shown`. Viewers watching now see the change within a few seconds. Only what is named moves.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/link" } },
  { name: "channel.list", summary: "Every channel with its keys (as hints), what feeds it (this mixer's programme, an encoder, or an address it pulls) and how that is going, the address to publish to over each protocol it has on, and what is live on it; and which ingest ports are open and for which channels.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/channels" } },
  { name: "channel.remove", summary: "Remove a channel and forget its keys. Sources it made that no scene holds go with it.", scope: "admin", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/channels/{id}" } },
  { name: "channel.set", summary: "Rename a channel, switch it on or off, or change its application name, whether its streams become sources, how its key is given, which protocols it takes (rtmp, srt, whip) or RTMPS and its port, or what feeds it (`feed`: programme, encoder, or pull with a url that is never read back). A port opens when the first channel needs it and closes when the last one stops. Only what is named moves.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/set" } },
  { name: "channel.thumbnail", summary: "A live channel stream's picture as a small JPEG in base64, {channel, stream, jpeg, width, height, at_ms}, or {pending: true, retry_after_ms} while the first keyframe is on its way. Keyframes only, about one a second, for ten seconds after an ask; nothing is decoded between asks. GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg serves the JPEG itself.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/channels/{id}/thumbnail" } },
  { name: "codec.list", summary: "Every codec and element in the catalogue, which of them this machine actually has, and what it would pick.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/codecs" } },
  { name: "config.get", summary: "The mixer's settings: each key's value in the config file, its default, when a change to it takes effect, and which keys are waiting for a restart. Secrets say only whether one is set.", scope: "admin", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/config" } },
  { name: "config.reset", summary: "Put settings back to their defaults by taking them out of the config file. Answers like config.set.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/config/reset" } },
  { name: "config.schema", summary: "Every setting config.set takes, as one JSON Schema: type, title, description, default, range or choices, and x-gmx-applies (live, next_source or restart).", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/config/schema" } },
  { name: "config.set", summary: "Change settings in the config file, keeping its comments. Every value is checked first and nothing is written unless all of them fit. Live keys take effect at once; the answer says which wait for the next source or a restart.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/config/set" } },
  { name: "core.api", summary: "Every method, event and type as JSON Schema. The same document as protocol.json and `godwinmix --api-info`.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/core/api" } },
  { name: "core.doctor", summary: "The environment checks: GStreamer, the elements, the config, the disk and the ports. The same list `gmx doctor` prints.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/core/doctor" } },
  { name: "core.info", summary: "What this core is, what it can do, and where its edges are.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/core/info" } },
  { name: "core.restart", summary: "Stop the mixer and have it started again, when something will start it again. On a supervised core (core.info restart.possible) it answers restarting: true and exits; the programme is off air until it is back. On a core started by hand it answers restarting: false, says how to restart it, and keeps running.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/core/restart" } },
  { name: "core.session_log", summary: "The append only record of everything that happened, back as far as you ask.", scope: "admin", mutating: true, destructive: false, rest: { method: "GET", path: "/api/v1/core/session_log" } },
  { name: "core.shutdown", summary: "Stop the mixer, and with it the programme. Nothing else takes the show off air, so this is deliberately its own call.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/core/shutdown" } },
  { name: "core.startup_report", summary: "How long each stage of the start took, and what was over the 250 ms mark.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/core/startup_report" } },
  { name: "core.status", summary: "The full state: programme, every source, every output, the multiview grid, the encoder backend and any ad break.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/core/status" } },
  { name: "core.subscribe", summary: "Subscribe to the event stream. WebSocket only: the core answers event/snapshot then deltas, ending every batch with event/flush.", scope: "read", mutating: false, destructive: false },
  { name: "device.discover", summary: "Ask every device plugin what it can see: cameras, NDI senders, publishers. Each candidate's params are ready for source.add.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/device/discover" } },
  { name: "feed.add", summary: "Add a live data feed: an http(s) address polled every `interval_s` (5 s at least, 30 by default, honouring ETag and Last-Modified), a ws(s) address whose messages are read as they come, or an http(s) event stream with format sse. Header values are sealed.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/add" } },
  { name: "feed.binding.add", summary: "Bind a value in a feed to a target: a source's param by path (`params.text`, `params.items`, `params.fields.headline`), a graphic's field through its update action, or a scene parameter. It writes at once if the feed has been read, and after that only when the value changes.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/binding/add" } },
  { name: "feed.binding.pause", summary: "Stop a binding writing, or start it again with paused false. Started again, it writes what the feed holds now.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/binding/pause" } },
  { name: "feed.binding.remove", summary: "Forget a binding. What it wrote stays on air.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/binding/remove" } },
  { name: "feed.binding.set", summary: "Change a binding's selection or target. Only what is named changes, and the value is written again at once.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/binding/set" } },
  { name: "feed.list", summary: "Every live data feed with its state (ok, failing with the reason, paused), when it was last read and last changed, and every binding with the value it last wrote.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/feed/list" } },
  { name: "feed.pause", summary: "Stop reading a feed, or start it again with paused false. While paused nothing is fetched and nothing is written; what was written stays on air.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/pause" } },
  { name: "feed.refresh", summary: "Fetch a polled feed now rather than at the end of its interval. A pushed feed that is waiting to reconnect tries at once.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/refresh" } },
  { name: "feed.remove", summary: "Stop and forget a feed, its sealed headers and every binding that reads it. What they wrote stays on air until something else changes it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/remove" } },
  { name: "feed.set", summary: "Change a feed's address, format, interval, timeout or headers. Only what is named changes; a header value of \"__secret__\" keeps the stored one.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/feed/set" } },
  { name: "feed.test", summary: "Fetch a feed once and show what came back: its top keys, a cut down copy, and every path with an example. With `select` (and `template`, `limit`, `join`) it also shows what that picks and what a binding would write. A path that picks nothing is refused with where it stopped and the keys there. Nothing is stored and nothing is written.", scope: "operate", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/feed/test" } },
  { name: "filter.add", summary: "Hang a filter on one source or on the programme, live.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/filters" } },
  { name: "filter.cutout", summary: "Whether the cutouts are ready: how many are still opening their model,              and so draw nothing of the camera, and how many cut the person out.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/filters/{id}/cutout" } },
  { name: "filter.list", summary: "Every filter in place, with what it is and where it sits.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/filters" } },
  { name: "filter.remove", summary: "Take a filter out of the pipeline.", scope: "operate", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/filters/{id}" } },
  { name: "filter.set", summary: "Change a filter's settings in place. A filter that cannot take the change while running says so rather than being restarted behind your back.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/filters/{id}/set" } },
  { name: "fx.assign", summary: "Choose the transition a take uses when it names none, for one scene or for every take.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/fx/assign" } },
  { name: "fx.fire", summary: "Play an effect over the programme once: drawn on top of whatever is on air until its clip ends.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/fx/fire" } },
  { name: "fx.import", summary: "Import a transition or effect from a file, a folder or a zip on the mixer's machine, measuring what it is and where it covers the picture.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/fx/import" } },
  { name: "fx.list", summary: "The imported transitions and effects, with what each is and whether it runs on the GPU here.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/fx/list" } },
  { name: "fx.preview", summary: "A moving preview of an item: twelve frames side by side in one JPEG, made once and kept.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/fx/preview" } },
  { name: "fx.remove", summary: "Delete an imported item from the library. The starter set cannot be deleted.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/fx/remove" } },
  { name: "fx.set", summary: "Change an imported item: its blend, its cut point, its length, whether it is a transition or an effect.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/fx/set" } },
  { name: "gallery.duplicate", summary: "Copy an item, shipped ones included, under a new name.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/gallery/duplicate" } },
  { name: "gallery.edit", summary: "Change an item's name, tags, description, zone or the values it fills its fields with.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/gallery/edit" } },
  { name: "gallery.export", summary: "Write gallery items to one zip on the mixer, to carry a look to another mixer.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/gallery/export" } },
  { name: "gallery.import", summary: "Take files into the gallery: a gallery zip, an SVG, an HTML page or folder, an OGraf package, a picture or a clip. Each is checked; refused ones say why and how to fix them.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/gallery/import" } },
  { name: "gallery.list", summary: "The Graphics gallery: every lower third, background, ticker, bug, title card, page, clip and virtual set, made here or shipped, with what each is and where it goes.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/gallery/list" } },
  { name: "gallery.place", summary: "Add a gallery item to a scene in its zone (a lower third low on the left, a background under everything, a bug in the corner), hidden until gallery.show. A set becomes a new scene.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/gallery/place" } },
  { name: "gallery.preview", summary: "A picture of a gallery item as it would land on the canvas, transparent parts over a checkerboard, drawn on demand.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/gallery/preview" } },
  { name: "gallery.remove", summary: "Delete a saved item and its files. Refused while a source shows it.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/gallery/remove" } },
  { name: "gallery.save", summary: "Save a graphic of any kind into the gallery with a name, tags and a description: an SVG template, an HTML page, a picture or clip, a ticker or text, or a virtual set.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/gallery/save" } },
  { name: "gallery.show", summary: "Show a placed gallery item on air, or hide it, taking its scene when that scene is not on air. For a set, take its scene.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/gallery/show" } },
  { name: "governor.calibrate", summary: "Measure this machine's encoders again, in the background, a few seconds of every core. Refused while anything is on air unless `confirm` is true.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/governor/calibrate" } },
  { name: "governor.status", summary: "The resource governor: when this machine was measured, what is in use and free on the CPU and each GPU encoder, and what was shed to keep the programme whole.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/governor/status" } },
  { name: "gpu.rebalance", summary: "Even the NVIDIA cards out: move the fewest channels placed by gpu auto from the busiest card to the idlest, by the work the governor holds on each. A channel placed by auto stays on its card while it runs, so this is the only thing that moves one, and each move restarts its encode. only limits it to some shows or channels; dry_run answers the moves and makes none. A station answers it.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/gpu/rebalance" } },
  { name: "gpu.status", summary: "Every NVIDIA GPU on this machine: encoder, decoder and 3D use, video memory, encoder sessions, temperature, power and clocks, now and over the last two minutes, and from a station the shows and channels converting on each. Read once a second from NVML or nvidia-smi while a client keeps asking, and not at all otherwise. No GPUs, and a note, on a machine without one.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/gpu/status" } },
  { name: "guest.invite.create", summary: "Invite a guest: a link with a key of its own that publishes only this guest's camera and microphone, as the source guest-<id>, and plays only this guest's return, the programme picture with everyone's sound but theirs. Answers the link and a QR code. It lasts a day unless expires_in_secs says otherwise.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/guest/invite/create" } },
  { name: "guest.invite.link", summary: "An invite's link and QR code again, to copy or show.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/guest/invite/link" } },
  { name: "guest.invite.list", summary: "Every invite, without its key: the guest's name, when it runs out, whether they are invited, joining, live or gone, their source and return bus, and talkback.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/guest/invite/list" } },
  { name: "guest.invite.revoke", summary: "Take an invite back. The guest's stream and return end at once, their source leaves every scene, and the link lets nobody in again.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/guest/invite/revoke" } },
  { name: "guest.talkback.set", summary: "Talk to one guest, or every guest that has joined, off air: on adds the talkback source to their return, off takes it out. The talkback source is kept muted on the programme. source picks another input to talk with.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/guest/talkback/set" } },
  { name: "headend.channel.add", summary: "Add channels: each a direct show with its input (UDP or RTP multicast or unicast MPEG-TS with a program, SRT, RTMP, RTSP, HLS or a file, and a backup), a profile (copy, a built in or saved one, or custom), its HLS output and any pushes. Checked and priced by show.add_many's dry run first; with dry_run nothing is made. Kept by the station across restarts.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/headend/channel/add" } },
  { name: "headend.channel.bulk", summary: "The same change to many channels at once: a profile (or custom settings), enabled, or the network card every multicast input joins on.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/headend/channel/bulk" } },
  { name: "headend.channel.follow", summary: "Give channels taken over from the followed Flussonic config back to it: the station stops keeping them and runs them as the file says.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/headend/channel/follow" } },
  { name: "headend.channel.list", summary: "Every headend channel: the ones the station keeps (set up here, or imported), then the streams of the Flussonic config it follows, each with its input, profile, HLS settings, outputs and the show it runs as. Also every transcode profile, built in and saved, and the video encoders this machine has.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/headend/channel/list" } },
  { name: "headend.channel.remove", summary: "Remove channels and their shows. A stream of the followed Flussonic config is hidden from it, not deleted from the file; headend.channel.follow brings it back.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/headend/channel/remove" } },
  { name: "headend.channel.update", summary: "Replace one channel whole. Only a change of input, profile or outputs makes its show again; a title or enabled moves in place. A stream of the followed Flussonic config is taken over: the station keeps it from then on and the file's later edits to it are not applied until headend.channel.follow.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/headend/channel/update" } },
  { name: "headend.export", summary: "The channels the station keeps, written in Flussonic's config language, with a note for each setting Flussonic has no word for.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/headend/export" } },
  { name: "headend.import", summary: "Make a Flussonic config into headend channels the station keeps, one per stream, each a show without compositing with its input, one HLS output and the transcoder line as its rendition, editable afterwards like any channel set up here. Takes the config's text or a path on the station's machine. A dry run, the default, answers the report (every stream, every line not carried, what the shows would cost) and makes nothing.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/headend/import" } },
  { name: "headend.profile.remove", summary: "Remove a saved profile. One some channel takes is refused unless move_to names the profile those channels take instead.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/headend/profile/remove" } },
  { name: "headend.profile.save", summary: "Save a transcode profile (codec, size and fit, bitrate, keyframes, deinterlace, the encoder on the GPU or the CPU, sound codec, bitrate and tracks), new or changed. Every channel that takes it follows the change.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/headend/profile/save" } },
  { name: "headend.scan", summary: "Listen to a multiplex (a multicast group and port, and the card) for a few seconds and list its programs: number, name and provider from the SDT, the PMT's streams, and the picture size, frame rate, sound codecs, channels and languages each one sent. Then add the ones wanted with headend.channel.add.", scope: "admin", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/headend/scan" } },
  { name: "headend.status", summary: "Whether this station follows a Flussonic config, which file, where Flussonic's URLs and API answer, and how many of its streams run as shows.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/headend/status" } },
  { name: "hls.sign", summary: "A viewer link to one HLS output that stops working after a time, and can be held to one address.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/hls/sign" } },
  { name: "log.gst", summary: "Raise GStreamer's own debug categories for a while, then let them fall back on their own.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/log/gst" } },
  { name: "log.levels", summary: "Every log level override in force, and the GStreamer categories still raised.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/log/levels" } },
  { name: "log.set", summary: "Change one instance's or one module's log level while the mixer runs.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/log/set" } },
  { name: "lut.import", summary: "Import a .cube, .3dl or PNG LUT from the mixer's machine or the media library into the LUT library.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/lut/import" } },
  { name: "lut.list", summary: "Every LUT the mixer has (camera conversions, built in looks, imported ones) and the saved presets.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/lut/list" } },
  { name: "lut.preset.remove", summary: "Delete a saved preset.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/lut/preset/remove" } },
  { name: "lut.preset.save", summary: "Save a look under a name: a LUT, how much of it, and a colour correction before it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/lut/preset/save" } },
  { name: "lut.preview", summary: "Small JPEG pictures of looks on a source, or on a test card, for a picker.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/lut/preview" } },
  { name: "lut.remove", summary: "Delete an imported LUT. The built in ones cannot be deleted.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/lut/remove" } },
  { name: "machine.status", summary: "The machine itself: its name, cores, CPU use of every process, memory, how long it and this process have been up, and its load average.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/machine/status" } },
  { name: "media.convert", summary: "Transcode a library file to a web safe copy, in the background.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/media/{id}/convert" } },
  { name: "media.folder.add", summary: "Make a folder in the media library, inside another when the name has a / in it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/media/folder/add" } },
  { name: "media.folder.list", summary: "Every folder in the media library with how many files are in it, and every tag in use.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/media/folder/list" } },
  { name: "media.folder.move", summary: "Rename a media folder, move it into another folder or to the top, or both. Sources using its files follow.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/media/folder/move" } },
  { name: "media.folder.remove", summary: "Remove a media folder, moving what is in it up a level or to the top first. No file is deleted.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/media/folder/remove" } },
  { name: "media.list", summary: "The clips in the library, with durations, whether each has audio, its folder and its tags.              Narrow it by folder, tag or words.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/media" } },
  { name: "media.move", summary: "Move library files into another folder, or rename one, on disk. Sources using them follow.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/media/{id}/move" } },
  { name: "media.remove", summary: "Delete a library file and its converted copy. Refused while it is a live source.", scope: "operate", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/media/{id}" } },
  { name: "media.tag", summary: "Change the tags of one library file or several: replace them, add some, or take some off.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/media/{id}/tag" } },
  { name: "media.upload", summary: "Stream a file into the library. HTTP only: the body is the file.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/media/upload" } },
  { name: "network.share", summary: "Let phones and other computers on the same network reach this mixer (enabled: true), or keep it to this computer (false). The address is fixed while the mixer runs, so this restarts it on the same port and the programme is off air for a few seconds: under the desktop app, or under a supervisor when the address comes from the config file. Otherwise it answers restarting: false and says why. Refused on a mixer with no control token.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/network/share" } },
  { name: "node.discover", summary: "Look for nodes on the local network over mDNS. A network without multicast finds nothing and the [nodes] table in the config is the way there.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/nodes/{id}/discover" } },
  { name: "node.enrol", summary: "Mint a one time enrolment token for a node. The answer carries the command to run on the other machine. The token is good for one enrolment and expires.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/nodes/{id}/enrol" } },
  { name: "node.get", summary: "One node: its clock offset, how long since its last heartbeat, the plugins it has, and the instances it is hosting.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/nodes/{id}" } },
  { name: "node.list", summary: "Every node this core knows about: the ones connected now, the ones that have gone quiet, and the ones the config expects that have never dialled in.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/nodes" } },
  { name: "node.remove", summary: "Forget a node. Its bridge is closed, every token minted for a plugin on it is revoked, and its certificate stops working. Sources placed on it go to the slate until they are moved or the node enrols again.", scope: "admin", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/nodes/{id}" } },
  { name: "output.add", summary: "Send the programme to another destination. The encoder is shared, so adding one costs nothing on air.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/outputs" } },
  { name: "output.get", summary: "One destination.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/outputs/{id}" } },
  { name: "output.list", summary: "Every destination, with its state, reconnect count and how much is buffered.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/outputs" } },
  { name: "output.reconnect", summary: "Drop and re-establish one destination's connection now, without waiting for its reconnect policy.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/outputs/{id}/reconnect" } },
  { name: "output.remove", summary: "Stop sending to a destination and forget it. Other outputs are unaffected.", scope: "operate", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/outputs/{id}" } },
  { name: "output.set", summary: "Change a destination in place: a new address with a new stream key, a new reconnect policy, a deeper outage buffer. The address is write only, so a client that only wants the buffer never has to hold the key.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/outputs/{id}/set" } },
  { name: "output.start", summary: "Send to a stopped destination again, with the address and key it kept.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/outputs/{id}/start" } },
  { name: "output.stop", summary: "Stop sending the programme to one destination and keep it, address, key and all, for output.start. Viewers on that platform see the stream end.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/outputs/{id}/stop" } },
  { name: "path.create", summary: "Make one new folder inside a folder path.list shows, and list it. A folder that is already there is listed rather than refused.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/path/create" } },
  { name: "path.list", summary: "The folders in one folder on the mixer, on any drive, and whether each is writable, for a folder picker. The roots offer home, the mixer's own folders and each drive or mounted volume. Files and hidden folders are never shown.", scope: "operate", mutating: true, destructive: false, rest: { method: "GET", path: "/api/v1/path/list" } },
  { name: "pipeline.clock", summary: "The clock every pipeline is running against, and how far each one has got.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/pipeline/clock" } },
  { name: "pipeline.dot", summary: "One pipeline as a graphviz graph: every element, every pad and the caps negotiated between them.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/pipeline/dot" } },
  { name: "pipeline.latency", summary: "How much delay one pipeline is carrying, and which stage put it there.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/pipeline/latency" } },
  { name: "pipeline.list", summary: "Every pipeline running right now, by the name the other pipeline methods accept.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/pipeline/list" } },
  { name: "pipeline.queues", summary: "Every queue in one pipeline with how full it is, fullest first. A queue that stays full is where the trouble is.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/pipeline/queues" } },
  { name: "plugin.add", summary: "Install a plugin, while live, from any source form: a GitHub release (owner/repo), a git URL, cargo:, npm:, pypi:, a local directory, or a bare name looked up in the marketplaces this mixer knows. The signature and the api level are checked before anything is copied.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/plugins" } },
  { name: "plugin.describe", summary: "One plugin in full: its manifest, the settings schema of every provide, and the description from each SKILL.md.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/plugins/{id}/describe" } },
  { name: "plugin.disable", summary: "Turn a plugin off without uninstalling it. It registers nothing and runs no process until it is enabled again.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/plugins/{id}/disable" } },
  { name: "plugin.enable", summary: "Turn a plugin back on. It registers what it declares and its instances start.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/plugins/{id}/enable" } },
  { name: "plugin.gallery", summary: "Every plugin the marketplaces list, once each, with its pictures, stars, downloads and tier, whether it is installed here, and whether it runs on this machine. Install one by passing its `install` to plugin.add. The community index is read by default; a copy younger than ten minutes is used as it is, and the last copy is used when the network is not there.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/plugins/gallery" } },
  { name: "plugin.list", summary: "Every plugin installed, with what it provides and what each running instance is costing in cpu, memory, latency, dropped buffers and restarts.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/plugins" } },
  { name: "plugin.reload", summary: "Read a plugin's directory again and swap its running instances one at a time, with the freeze frame covering each.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/plugins/{id}/reload" } },
  { name: "plugin.remove", summary: "Uninstall a plugin and unwind everything it registered: its provides, its tools, its panels, its hooks and its discovery matchers.", scope: "admin", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/plugins/{id}" } },
  { name: "plugin.search", summary: "Search every marketplace this mixer knows for a plugin, by name, description or kind. Answers what `gmx plugin add <name>` would install.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/plugins/search" } },
  { name: "plugin.settings.get", summary: "A plugin's settings as they stand, with its schema beside them.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/plugins/{id}/settings" } },
  { name: "plugin.settings.set", summary: "Change a plugin's settings. A plugin that cannot take a change while running says so rather than being restarted behind your back.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/plugins/{id}/settings" } },
  { name: "plugin.stats", summary: "Per instance cpu, memory, media latency, dropped buffers and restarts, refreshed once a second.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/plugins/{id}/stats" } },
  { name: "plugin.update", summary: "Fetch a newer build of a plugin, install it beside the one that is running, and prove it starts. A build that does not answer `initialize` within ten seconds is rolled back and the plugin that was working stays working.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/plugins/{id}/update" } },
  { name: "presence.list", summary: "Every client connected to /rpc: its client id, token, label, device, the scene it says it is editing and when it connected. `you` marks the caller.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/presence/list" } },
  { name: "presence.set", summary: "Tell everybody else which scene this connection is editing, or none, and optionally a name for the device. Changes nothing on air.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/presence/set" } },
  { name: "preset.apply", summary: "Put a preset on this core: its config, its scenes, its layout, its theme and its gallery mode. Pass dry_run to get the plan and write nothing.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/preset/apply" } },
  { name: "preset.list", summary: "Every preset this core can apply: the six built in, plus anything installed beside the binary or under ~/.godwinmix/presets.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/preset/list" } },
  { name: "preset.save", summary: "Turn this core's working setup into a preset directory somebody else can apply. Stream keys and the control token are replaced with placeholders.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/preset/save" } },
  { name: "preview.close", summary: "Give up a raw frame socket. The socket goes when the last holder closes it.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/preview/close" } },
  { name: "preview.open", summary: "Open a raw frame socket on this machine for a source or the programme, and answer with its path. No encode anywhere: a client on the same host reads the frames the mixer already has. Close it with preview.close.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/preview/open" } },
  { name: "program.get", summary: "What is on air, the programme running time, and what revert would go back to.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/program" } },
  { name: "program.golive", summary: "One call to put a web page on air: add the page, add the destination, and take the page as soon as it renders.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/program/golive" } },
  { name: "program.history", summary: "The last hundred takes, newest first, with the token that asked for each.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/program/history" } },
  { name: "program.key.list", summary: "The downstream keys on air, bottom first.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/program/key/list" } },
  { name: "program.key.set", summary: "Put a scene on air as a downstream key, above whatever is taken, or take it off.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/program/key/set" } },
  { name: "program.revert", summary: "Take back to the shot before this one.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/program/revert" } },
  { name: "program.take", summary: "Put a scene or a source on programme. The cut is instant and the outgoing stream is not disturbed.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/program/take" } },
  { name: "program.thumbnail", summary: "What is on air as a small JPEG in base64, {jpeg, width, height, at_ms}, or {pending: true} while the first picture is on its way. An ask keeps one picture a second coming for ten seconds; nothing runs between asks.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/program/thumbnail" } },
  { name: "program.transitions", summary: "Every transition a take may name on this core, with the params each reads, and what an item's enter and exit may be.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/program/transitions" } },
  { name: "project.export", summary: "This mixer as one project file: settings, sources, outputs and renditions, channels, scenes, the page's layout, and its clips by name and size. Keys only with include_secrets.", scope: "admin", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/project/export" } },
  { name: "project.import", summary: "Open a project file: answers with what it would change (dry_run is true unless false is sent), then replaces this mixer's setup or merges beside it. Says which settings wait for a restart.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/project/import" } },
  { name: "prompter.get", summary: "The prompter now: the script on it, its rows and markers, the position at at_ms on the mixer's clock, the speed in rows a second, whether it plays, and the look.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/prompter" } },
  { name: "prompter.load", summary: "Put a script on the prompter, at the top and paused unless play is true.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/load" } },
  { name: "prompter.pause", summary: "Stop the prompter where it is.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/pause" } },
  { name: "prompter.play", summary: "Start the prompter scrolling, at speed when given. From the end it starts again at the top.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/play" } },
  { name: "prompter.rows", summary: "The script on the prompter broken into rows at line_chars, the unit every position is counted in. A screen asks again when updated_ms or line_chars changes.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/rows" } },
  { name: "prompter.script.get", summary: "One prompter script with its text.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/prompter/script/get" } },
  { name: "prompter.script.list", summary: "Every prompter script kept on the station, with its title, size and markers, and which one is on the prompter. Without the text.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/prompter/script/list" } },
  { name: "prompter.script.remove", summary: "Forget a prompter script. When it is on the prompter the screens go empty.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/script/remove" } },
  { name: "prompter.script.save", summary: "Make a prompter script or replace the one with the same id. A line starting with # is a marker; *word* is italic and **word** bold. Saving the script on the prompter changes every screen at once and keeps the place.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/script/save" } },
  { name: "prompter.seek", summary: "Move the prompter: to a row, to a fraction of the way through, to a marker by name or number, a number of markers on or back (step), or a number of rows (by).", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/seek" } },
  { name: "prompter.set", summary: "Change how the text looks on every screen: line_chars (the text size, as characters a row), margin, mirror and the cue line. Only what is named changes.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/set" } },
  { name: "prompter.speed", summary: "Set the speed in rows a second (speed), or change it (by). Negative scrolls back. The screens carry on from where they are, so it can be sent as often as wanted.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/prompter/speed" } },
  { name: "rendition.plan", summary: "What the planner built for every output that asked for a rendition: each node, what it serves, which encoder and why, and the totals.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/rendition/plan" } },
  { name: "rendition.presets", summary: "Every rendition preset, priced on this machine by the governor. One this machine cannot make says so, with why.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/rendition/presets" } },
  { name: "replay.event.delete", summary: "Forget a replay event. The recording it pointed at is not touched.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/replay/event/delete" } },
  { name: "replay.event.list", summary: "Every replay event, oldest first.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/replay/event/list" } },
  { name: "replay.event.rename", summary: "Give a replay event a name.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/replay/event/rename" } },
  { name: "replay.get", summary: "Whether replay is on, each angle's buffer depth and size, and every event.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/replay" } },
  { name: "replay.mark", summary: "Set an in point (now, or `seconds` ago) or an out point, or make an event of the last `seconds`.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/replay/mark" } },
  { name: "replay.play", summary: "Play an event, or the last seconds of an angle, on a replay source, added if it is not there.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/replay/play" } },
  { name: "replay.save", summary: "Write an event, or the whole buffer of one angle, to an MP4 in the media folder, without encoding it again.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/replay/save" } },
  { name: "replay.set", summary: "Change a playing replay's angle or speed, from the frame it is on.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/replay/set" } },
  { name: "replay.start", summary: "Record these angles, each the last `seconds`. Called again, it changes them in place.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/replay/start" } },
  { name: "replay.stop", summary: "Stop recording, free every buffer and forget every event.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/replay/stop" } },
  { name: "scene.add", summary: "Make an empty scene, or one built from a set of sources.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes" } },
  { name: "scene.apply_graphic", summary: "Fill a graphic that is on a scene, by field name, and optionally play it on or take it off. Answers with the records and, if asked, a still.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/apply_graphic" } },
  { name: "scene.apply_layout", summary: "Apply a layout, making a scene or reshaping one that exists. Applying onto an existing scene keeps the item ids, so the change is a ramp and not a cut.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/apply_layout" } },
  { name: "scene.create_from", summary: "A scene from a set of sources, laid out by the built in layout for that count (full, two-box, three-box, quad, then a grid) or by a named one. Pictures from the media library become sources, and a keyed layout such as virtual-set guesses its key colour from the camera.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/create_from" } },
  { name: "scene.duplicate", summary: "A copy of a scene with new ids throughout, so editing the copy cannot touch the original.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/{id}/duplicate" } },
  { name: "scene.edit.apply", summary: "Write a draft back into the live document. Refused, with what changed and who changed it, when somebody changed the scene after the draft was taken; force: true applies it anyway.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/edit/apply" } },
  { name: "scene.edit.begin", summary: "Take a working copy of a scene. Editing is off air by default: the draft is written back on the next take of that scene, or when you apply it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/edit/begin" } },
  { name: "scene.edit.discard", summary: "Throw a draft away. The live document is untouched.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/edit/discard" } },
  { name: "scene.export", summary: "The whole collection: as JSON, or as a zip bundle carrying its assets with a hash each, which is what you send somebody.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/export" } },
  { name: "scene.get", summary: "One scene: its records and where every item actually lands on the canvas.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/{id}" } },
  { name: "scene.graphic.list", summary: "Every graphic template this core can place, with what each one takes.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/graphic/list" } },
  { name: "scene.history.mark", summary: "Group the changes that follow into one undo step, until the next mark. This is what makes a drag of forty moves one Ctrl+Z.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/history/mark" } },
  { name: "scene.import", summary: "Read a collection bundle, a zip or the directory it unpacks to, and add its scenes to this one. Answers with a relink report for any asset that did not come across.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/import" } },
  { name: "scene.import.obs", summary: "Read an OBS Studio scene collection and add its scenes to this one. Send the file's text as `content` (what a page's file picker reads) or a `path` on the mixer's machine. With `add_sources: true` the sources the scenes draw are added through source.add, and the answer says which were added and why any were not.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/import/obs" } },
  { name: "scene.item.add", summary: "Put something on a scene's canvas. With no transform it lands in the next free cell, so a drop never needs a dialog.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/add" } },
  { name: "scene.item.align", summary: "Line items up on an edge: left, right, top, bottom, center-x or center-y.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/align" } },
  { name: "scene.item.arrange_grid", summary: "Lay items out in a grid of `cols` columns.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/arrange_grid" } },
  { name: "scene.item.bind", summary: "Bind a geometry property to an expression over the collection's parameters, so changing a number moves everything that follows it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/bind" } },
  { name: "scene.item.copy", summary: "Copy an item into another scene. The copy keeps the transform and the filters and gets a new id.", scope: "operate", mutating: true, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/item/copy" } },
  { name: "scene.item.cover_canvas", summary: "Put items over the whole canvas, filling it and letting the overflow go.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/cover_canvas" } },
  { name: "scene.item.distribute", summary: "Space items evenly between the two on the ends, horizontally or vertically.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/distribute" } },
  { name: "scene.item.filter.add", summary: "Hang a filter on one item, so a camera keyed in one scene is not keyed in all of them.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/filter/add" } },
  { name: "scene.item.filter.remove", summary: "Take a filter off an item.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/scenes/item/filter/remove" } },
  { name: "scene.item.filter.set", summary: "Change one of an item's filters, or turn it off without taking it out.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/filter/set" } },
  { name: "scene.item.fit_to_canvas", summary: "Put items over the whole canvas, keeping their aspect ratio inside it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/fit_to_canvas" } },
  { name: "scene.item.group", summary: "Put items into a group. The picture does not change.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/group" } },
  { name: "scene.item.match_size", summary: "Make items the same size as another one.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/match_size" } },
  { name: "scene.item.move", summary: "Move an item to another scene, keeping its transform and filters.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/move" } },
  { name: "scene.item.remove", summary: "Take an item off a scene.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/scenes/item/remove" } },
  { name: "scene.item.reorder", summary: "Move an item up or down the stack, between two named neighbours.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/reorder" } },
  { name: "scene.item.schema", summary: "What one item type takes: a graphic's OGraf schema, or a source or filter plugin's settings schema. The same JSON Schema every client renders an inspector from.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/item/schema" } },
  { name: "scene.item.set", summary: "Assign an item's properties. Only the keys named move; the rest are left alone, so calling it twice with the same body changes nothing the second time.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/set" } },
  { name: "scene.item.ungroup", summary: "Take a group apart, leaving every child exactly where it looked.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/item/ungroup" } },
  { name: "scene.layout.copy", summary: "Read one scene's geometry, to paste onto another.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/layout/copy" } },
  { name: "scene.layout.list", summary: "The layouts that ship with the core, with the parameters each one takes.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/layout/list" } },
  { name: "scene.layout.paste", summary: "Put one scene's geometry onto another's items, matched by name first and slot order second. Items that match nothing are left alone.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/layout/paste" } },
  { name: "scene.list", summary: "Every scene in the collection, with how many items it has, the sources it draws and whether it is armed.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes" } },
  { name: "scene.params.get", summary: "The collection's typed parameters, readable without their values, so a client discovers what is fillable before filling it.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/params/get" } },
  { name: "scene.params.set", summary: "Set the collection's parameter values, declaring any that are new. A `{{name}}` in any string property of any item follows them, so one call changes every lower third that uses it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/params/set" } },
  { name: "scene.preview.frame", summary: "A still of the armed scene as base64 JPEG, the floor every client has.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/preview/frame" } },
  { name: "scene.preview.set", summary: "Arm a scene. The armed scene is the preview, and program.take with no argument takes it. after_take sets what is armed after a take, for every client.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/preview/set" } },
  { name: "scene.redo", summary: "Put back what your undo took away.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/redo" } },
  { name: "scene.remove", summary: "Delete a scene. What is on air is not touched.", scope: "operate", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/scenes/{id}" } },
  { name: "scene.rename", summary: "Change a scene's name, its colour, or both. Names and colours live on the document, so every client, the tally and an agent see the same ones.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/{id}/rename" } },
  { name: "scene.transaction.abort", summary: "Throw your batch away. What you changed in it goes back to where it was, except where somebody else has changed it since.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/transaction/abort" } },
  { name: "scene.transaction.begin", summary: "Start a batch. Everything you do until the commit applies on one frame or not at all, and undoes in one step. Other clients' edits go on meanwhile.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/transaction/begin" } },
  { name: "scene.transaction.commit", summary: "Apply the batch.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/transaction/commit" } },
  { name: "scene.undo", summary: "Undo your last change. Each client has its own stack, so this never takes back somebody else's. A drag marked with scene.history.mark undoes as one step.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/scenes/undo" } },
  { name: "scene.validate", summary: "Overlaps, items off the canvas, safe area breaches and missing sources: what to fix before saying a scene is done.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/scenes/validate" } },
  { name: "setup.get", summary: "Where one piece stands, without starting anything.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/setup" } },
  { name: "setup.list", summary: "Where each piece the mixer sets up on first use stands: the browser renderer (`web`) and every first party plugin this copy carries.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/setup/list" } },
  { name: "setup.start", summary: "Set a piece up now, or join the set up already running, and answer at once with where it stands. Progress follows as `event/setup.changed`. Sources waiting on the piece start by themselves when it is ready.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/setup/start" } },
  { name: "sfx.import", summary: "Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sfx/import" } },
  { name: "sfx.list", summary: "Every sound pad, with its label, gain, bus and key, and the plays sounding now.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/sfx/list" } },
  { name: "sfx.play", summary: "Fire a pad once into the programme mix, or its bus. Several can sound at once.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sfx/play" } },
  { name: "sfx.remove", summary: "Delete a pad and its file, stopping any play of it first.", scope: "operate", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/sfx/remove" } },
  { name: "sfx.set", summary: "Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sfx/set" } },
  { name: "sfx.stop", summary: "Stop one play by id, every play of a pad by name, or with neither every pad sounding.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sfx/stop" } },
  { name: "show.add", summary: "Make another show and start it: empty, a copy of a show (without its outputs, so nothing goes out twice), or from a project file.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows" } },
  { name: "show.add_many", summary: "Make many shows in one call, such as every channel of a headend. The whole batch is checked first. With dry_run (the default) nothing is made: the answer says what would be, what its renditions would cost and whether the governor would admit them. Without it, every show that fits is made and the rest are refused with why; a show is made whole or not at all.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/add_many" } },
  { name: "show.close", summary: "Close a show from the page's tab row, as quitting closes the app: nothing of it is deleted. It stops, and stays stopped across a restart of the station, unless keep_running, when it carries on in the background. Refused for the last open show. show.open brings it back.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/{id}/close" } },
  { name: "show.list", summary: "Every show on this machine: its name, whether it is running, what is on air, what its outputs send and what its process costs. `current` is the show a client reaches when it names none.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/shows" } },
  { name: "show.open", summary: "Put a closed show back in the tab row. One that closing stopped starts again.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/{id}/open" } },
  { name: "show.output.add", summary: "Send a show without compositing to another place: an address (SRT, RTMP, UDP, RTP or RIST), a platform and its key, or hls://<name> to serve it as HLS from this port. Left without a rendition it copies the input's bytes; with one it is planned and admitted by the governor. The key is write only.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/{id}/output/add" } },
  { name: "show.output.remove", summary: "Stop one output of a show without compositing and forget it, key and all.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/shows/{id}/output/remove" } },
  { name: "show.output.set", summary: "Change one output of a show without compositing, naming only what moves: another address, a new key, on or off, copy or a rendition.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/{id}/output" } },
  { name: "show.remove", summary: "Stop a show and remove it with its folder. Refused for the last show and for main, the show the station was started with.", scope: "admin", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/shows/{id}" } },
  { name: "show.remove_many", summary: "Stop and remove many shows. Each id that cannot go (main, or one not there) is refused with why, and the rest go.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/shows/remove_many" } },
  { name: "show.rename", summary: "Give a show another name. Its id stays.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/{id}/rename" } },
  { name: "show.set", summary: "Change a show's name, its input, or whether it composites. Turning compositing on starts a show process whose one source is the input and moves the outputs to it; turning it off hands them back to the direct host, when the show has one source and no scenes in use. A switch can take half a minute, so it answers at once with a task_id and the show as it is; task.get with that id carries this answer, with how long the outputs were off, once it is done.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/{id}/set" } },
  { name: "show.start", summary: "Start a stopped or failed show.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/{id}/start" } },
  { name: "show.stats", summary: "Health, input numbers and each output's numbers for many shows in one read, from what the station already holds, so it is cheap to call every second for two hundred shows. `fields` narrows it to health, input or outputs.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/shows/stats" } },
  { name: "show.stop", summary: "Stop a show. It keeps its config, and stays stopped when the station starts again, until show.start.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/shows/{id}/stop" } },
  { name: "snapshot.get", summary: "One JPEG: the whole contact sheet, the programme, or one source cut out of the mosaic.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/snapshot/{id}" } },
  { name: "source.add", summary: "Add a source while the mixer runs. Answers with the id it got and the whole source record.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources" } },
  { name: "source.audio.set", summary: "Move a source's audio: the fader, the mute, and for a superimposed page the balance between its own sound and the videos under it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/audio" } },
  { name: "source.backup.return", summary: "Go back from the backup to the source now, over the rule's transition. Refused while the source has no picture.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/backup/return" } },
  { name: "source.backup.stay", summary: "Keep the backup on even once the source is back, until source.backup.return.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/backup/stay" } },
  { name: "source.duplicate", summary: "Add another source like one the mixer has: the same address and settings under a new id. A client cannot do this with source.add, because the address it is shown has everything after the host cut off.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/duplicate" } },
  { name: "source.get", summary: "One source. Refused with the ids that exist when there is no such source.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/sources/{id}" } },
  { name: "source.group", summary: "Put sources in a tray folder. A tag for finding things, not a group on the canvas.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/group" } },
  { name: "source.key_color", summary: "The colour to key a source on: the colour at a point of its picture, or with no point the green or blue screen it stands in front of.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/key_color" } },
  { name: "source.list", summary: "Every source, with its state, whether it has video and audio, and its fader.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/sources" } },
  { name: "source.missing", summary: "Sources that are not running, and why: failed, could not be started (with the error and the action that fixes it), removed, or unknown. Pass the ids a scene draws, or none for every one the mixer knows about.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/missing" } },
  { name: "source.on_loss.clear", summary: "Take a source's backup away. If the backup is on now, the source is drawn as itself again at once.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/on_loss/clear" } },
  { name: "source.on_loss.set", summary: "Give a source a backup: another source drawn in its place, wherever it appears, once it has had no picture for after_secs, and taken off again when it is back. Only the fields named change; a source with no backup yet needs `backup`.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/on_loss" } },
  { name: "source.page.input", summary: "Click, scroll and type into a web page source, as a person would in a browser. Points are shares of the page from 0.0 to 1.0. Nothing waits on the page: events the renderer cannot keep up with are dropped and counted.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/page/input" } },
  { name: "source.page.navigate", summary: "Take a web page source to another address, or back, forward or reload. A new address is kept as the source's own, so a saved project opens it there.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/page/navigate" } },
  { name: "source.remove", summary: "Remove a source. If it is on programme the mixer cuts to the slate first.", scope: "operate", mutating: true, destructive: true, rest: { method: "DELETE", path: "/api/v1/sources/{id}" } },
  { name: "source.restart", summary: "Build a source's pipeline again now, rather than waiting for its next retry. For a source that could not be started or was removed, use source.restore.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/restart" } },
  { name: "source.restore", summary: "Put back a source that source.remove took away, as it was: same id, address, settings, fader and mute. The mixer remembers the last sixteen it removed, until it restarts.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/restore" } },
  { name: "source.seek", summary: "Move a seekable source to a position. Answers with where it actually landed.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/seek" } },
  { name: "source.set", summary: "Change a running source: its name and colour, its params, or where it runs. The name and colour live on the scene document. Moving a source between the core, a sidecar and a node is `place`; the programme keeps its frame rate across the move and the compositor covers the swap.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/sources/{id}/set" } },
  { name: "task.cancel", summary: "Ask a piece of long running work to stop. Cooperative: the answer says the request landed, not that the work has stopped yet.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/tasks/{id}/cancel" } },
  { name: "task.get", summary: "How a piece of long running work is getting on, and its answer once it has one.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/tasks/{id}" } },
  { name: "task.list", summary: "Every background job this core knows about, newest first.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/tasks" } },
  { name: "template.check", summary: "Read an SVG or HTML template the way saving or drawing it would, and say what to fix. Writes nothing.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/template/check" } },
  { name: "template.fields", summary: "A running graphic's fields: each one's label, type, default and what it shows now.", scope: "read", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/template/fields" } },
  { name: "template.get", summary: "One template, with its SVG or HTML as written.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/template" } },
  { name: "template.list", summary: "The graphic templates: the built in packs and the SVG and HTML templates in the media library, each with its fields.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/template/list" } },
  { name: "template.save", summary: "Check an SVG or HTML template and write it into the media library.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/template/save" } },
  { name: "token.create", summary: "Make a token for one phone or tablet, with the read, operate (the default) or admin scope. The secret is in this answer and nowhere else: the mixer keeps only a digest of it. Open the page at https://<host>:<port>/#token=<token> to sign the device in.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/token/create" } },
  { name: "token.list", summary: "Every device token: its id, label, scope and when it was made. Never a secret.", scope: "admin", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/token/list" } },
  { name: "token.revoke", summary: "Take a device token back. The device's next call is refused, including on a connection it already has open.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/token/revoke" } },
  { name: "tool.call", summary: "Call one of a plugin's tools, in MCP's shape. The name is `<plugin>/<tool>`, or the bare tool name when only one plugin has it.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/tool/call" } },
  { name: "ui.style.get", summary: "The operator's own stylesheet for the web UI, applied after the theme on every page of this install. Empty when there is none.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/ui/style/get" } },
  { name: "ui.style.set", summary: "Keep a stylesheet for the web UI, applied after the chosen theme on every page of this install: override the theme's custom properties (--accent, --bg and the rest) or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/ui/style/set" } },
  { name: "user.add", summary: "Make an account with a username, a role (view, operate or admin) and a password of at least 8 characters. The first account must be an admin, and once one exists the page asks everybody for a username and password instead of a token.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/user/add" } },
  { name: "user.list", summary: "Every account: its name, role, whether it is disabled, and how many sessions it has signed in. Never a password.", scope: "admin", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/user/list" } },
  { name: "user.remove", summary: "Remove an account and end every session it has at once. The last admin cannot be removed while other accounts remain.", scope: "admin", mutating: true, destructive: true, rest: { method: "POST", path: "/api/v1/user/remove" } },
  { name: "user.reset_password", summary: "Give an account a new password, for somebody who forgot theirs. Every session it has ends, so whoever knew the old password is signed out.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/user/reset_password" } },
  { name: "user.sessions", summary: "The signed in browsers, everybody's or one account's: when each signed in, from which address and browser, when it expires and when it was last seen.", scope: "admin", mutating: false, destructive: false, rest: { method: "POST", path: "/api/v1/user/sessions" } },
  { name: "user.sign_out", summary: "End sessions: one by its id, every session of one account by its name, or with neither every session of everybody. Each browser it ends is asked to sign in again on its next call.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/user/sign_out" } },
  { name: "user.update", summary: "Change an account's role, confirm policy, or whether it is disabled. Disabling ends every session it has at once. The last admin cannot be disabled or given a lower role.", scope: "admin", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/user/update" } },
  { name: "vitals.get", summary: "This show's health (its state and alarms, null in the first second) and the thresholds they are judged by.", scope: "read", mutating: false, destructive: false, rest: { method: "GET", path: "/api/v1/vitals" } },
  { name: "vitals.set", summary: "Change the alarm thresholds, or whether a mosaic is kept up for the black and freeze checks while nobody is looking. Fields left out keep their defaults; a duration of 0 switches that check off. Applies within a second.", scope: "operate", mutating: true, destructive: false, rest: { method: "POST", path: "/api/v1/vitals/set" } },
] as const;

/** The `ext` keys this api_level knows, and whether the core implements them yet. */
export const EXT_KEYS: Readonly<Record<string, { value: string; implemented: boolean }>> = {
  "multiview": { value: "{fps: 1..30, width: 320..1920} or false", implemented: true },
  "meters": { value: "true", implemented: true },
  "tally": { value: "true", implemented: true },
  "positions": { value: "true", implemented: true },
  "thumb": { value: "{fps}", implemented: false },
  "preview": { value: "{fps, width} or \"full\"", implemented: true },
  "programme": { value: "{fps, width} or true", implemented: true },
  "telemetry": { value: "{hz: 1..10}", implemented: false },
  "agent": { value: "true or thresholds", implemented: false },
};

export const EVENT_NAMES: readonly EventName[] = [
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
];

/**
 * One method per protocol method, over whatever transport the subclass has.
 *
 * `Client` extends this and replaces `_call`. Nothing else here knows how
 * the call travels, which is why the same generated file serves the
 * WebSocket client and anything else that can answer a JSON-RPC request.
 */
export class GeneratedMethods {
  /** Replaced by Client. Sends one call and answers its result. */
  _call(method: string, params: Record<string, unknown>): Promise<unknown> {
    return Promise.reject(new Error(`no transport for ${method}: build this object with connect()`));
  }

  /** Change the signed in person's own password, given the current one. Every other session of theirs ends; this one stays signed in. A token has no password and is refused. */
  accountChangePassword(params: AccountPasswordRequest): Promise<SignedOut> {
    return this._call("account.change_password", params as unknown as Record<string, unknown>) as Promise<SignedOut>;
  }

  /** Who this call is signed in as: the account and its role for a sign in, or that it is a token. Also whether this mixer has accounts at all. */
  accountGet(): Promise<AccountInfo> {
    return this._call("account.get", {}) as Promise<AccountInfo>;
  }

  /** Cut a running ad short, or disarm one that is scheduled. */
  adbreakEnd(): Promise<Record<string, unknown>> {
    return this._call("adbreak.end", {}) as Promise<Record<string, unknown>>;
  }

  /** Interrupt the programme with a clip, then rejoin live when it ends. */
  adbreakStart(params: AdBreakRequest): Promise<Record<string, unknown>> {
    return this._call("adbreak.start", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Set an AI agent tool up to use this mixer: its MCP config gets one entry, godwinmix, that runs this mixer's own executable, and its skills folder gets the GodwinMix skills. Other entries are kept and a changed file is copied aside first. dry_run answers every file it would write. The answer says how to start the tool and a first thing to ask it. */
  agentSetup(params: SetupRequest): Promise<Setup> {
    return this._call("agent.setup", params as unknown as Record<string, unknown>) as Promise<Setup>;
  }

  /** The compact document written for agents: the programme, each source's state and a motion score saying how much its picture is changing. */
  agentState(params: AgentStateRequest = {}): Promise<Record<string, unknown>> {
    return this._call("agent.state", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** The AI agent tools this mixer can set up, the ones installed on its machine first, each with what was found: a command on PATH or a config folder. */
  agentTools(): Promise<Detected[]> {
    return this._call("agent.tools", {}) as Promise<Detected[]>;
  }

  /** Add a bus beside the programme mix, live. Nothing is built for buses until the first one. */
  audioBusAdd(params: BusConfig): Promise<BusStatus> {
    return this._call("audio.bus.add", params as unknown as Record<string, unknown>) as Promise<BusStatus>;
  }

  /** The programme master, every bus with its sends, and the sources marked cue. */
  audioBusList(): Promise<AudioStatus> {
    return this._call("audio.bus.list", {}) as Promise<AudioStatus>;
  }

  /** Take a bus out, live. Refused while an output takes its sound from it. */
  audioBusRemove(params: BusIdRequest): Promise<BusIdRequest> {
    return this._call("audio.bus.remove", params as unknown as Record<string, unknown>) as Promise<BusIdRequest>;
  }

  /** Change a bus in place: its name, master, mute, the source a mix minus leaves out, or its sound card. */
  audioBusSet(params: BusSetRequest): Promise<BusStatus> {
    return this._call("audio.bus.set", params as unknown as Record<string, unknown>) as Promise<BusStatus>;
  }

  /** Mark or clear a source for the cue bus. `solo` clears every other mark first. */
  audioCueSet(params: CueSetRequest): Promise<AudioStatus> {
    return this._call("audio.cue.set", params as unknown as Record<string, unknown>) as Promise<AudioStatus>;
  }

  /** The sound outputs on the mixer's machine that a bus can play on. */
  audioDeviceList(): Promise<AudioDeviceList> {
    return this._call("audio.device.list", {}) as Promise<AudioDeviceList>;
  }

  /** Move the programme's master fader or mute. Only what is named moves. */
  audioMasterSet(params: MasterSetRequest = {}): Promise<MasterConfig> {
    return this._call("audio.master.set", params as unknown as Record<string, unknown>) as Promise<MasterConfig>;
  }

  /** Set how much of one source goes to one bus. 0 takes it off the bus. */
  audioSendSet(params: SendSetRequest): Promise<BusStatus> {
    return this._call("audio.send.set", params as unknown as Record<string, unknown>) as Promise<BusStatus>;
  }

  /** Make a channel and its first key, which is in this answer. channel.key.reveal reads it again later. `feed` says what gives it its picture: {"kind": "programme"} for this mixer's programme, {"kind": "pull", "url": ...} for a stream it pulls, or an encoder publishing to it when left out. */
  channelAdd(params: ChannelAddRequest): Promise<ChannelAdded> {
    return this._call("channel.add", params as unknown as Record<string, unknown>) as Promise<ChannelAdded>;
  }

  /** Make a self signed certificate for RTMPS, for this machine's addresses unless names are given. Encoders must be told to accept it; one from a certificate authority needs no such step. */
  channelCertificateGenerate(params: CertificateGenerateRequest = {}): Promise<CertificateInfo> {
    return this._call("channel.certificate.generate", params as unknown as Record<string, unknown>) as Promise<CertificateInfo>;
  }

  /** Give RTMPS a certificate: the PEM of the certificate (and its chain) and of its private key, as a certificate authority issued them. Checked before it is kept; the key is sealed and never read back. */
  channelCertificateSet(params: CertificateSetRequest): Promise<CertificateInfo> {
    return this._call("channel.certificate.set", params as unknown as Record<string, unknown>) as Promise<CertificateInfo>;
  }

  /** Send a channel's stream on to YouTube, Facebook, Twitch, an RTMP server or an SRT receiver as it arrives. Nothing is decoded or encoded. The key is write only. */
  channelDestinationAdd(params: AddDestinationRequest): Promise<Record<string, unknown>> {
    return this._call("channel.destination.add", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Stop sending a channel's stream to one destination and forget it. The publisher and the other destinations are not touched. */
  channelDestinationRemove(params: RemoveDestinationRequest): Promise<Record<string, unknown>> {
    return this._call("channel.destination.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Change one of a channel's destinations, naming only what moves: a new key, another server, which stream it sends, on or off. A key left out is kept. */
  channelDestinationSet(params: SetDestinationRequest): Promise<Record<string, unknown>> {
    return this._call("channel.destination.set", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Send the programme where one of a channel's destinations points, with its key and              format, as a new output. The key is read inside the core and never sent back.              `remove` (on unless false) takes the destination off the channel. */
  channelDestinationToOutput(params: DestinationToOutputRequest): Promise<Record<string, unknown>> {
    return this._call("channel.destination.to_output", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** One channel. */
  channelGet(params: IdRequest): Promise<Channel> {
    return this._call("channel.get", params as unknown as Record<string, unknown>) as Promise<Channel>;
  }

  /** Make another key for a channel, to give to one more person or encoder. The key is in this answer, and channel.key.reveal reads it again later. */
  channelKeyAdd(params: ChannelKeyAddRequest): Promise<KeyAdded> {
    return this._call("channel.key.add", params as unknown as Record<string, unknown>) as Promise<KeyAdded>;
  }

  /** Take one key back. A publisher on air with it is cut off and the next one is turned away; the other keys are untouched. */
  channelKeyRemove(params: ChannelKeyRemoveRequest): Promise<Channel> {
    return this._call("channel.key.remove", params as unknown as Record<string, unknown>) as Promise<Channel>;
  }

  /** Read one key of a channel back, to give it to an encoder again. Admin only; a list shows only the last four characters. Each read is logged with who asked, never with the key. */
  channelKeyReveal(params: ChannelKeyRevealRequest): Promise<KeyRevealed> {
    return this._call("channel.key.reveal", params as unknown as Record<string, unknown>) as Promise<KeyRevealed>;
  }

  /** Add a link viewers can click on the channel's watch page: a label and an http or https address, shown at once unless `shown` is false, `below` the player or `over` it. Twelve at most on a channel. */
  channelLinkAdd(params: ChannelLinkAddRequest): Promise<ChannelLinks> {
    return this._call("channel.link.add", params as unknown as Record<string, unknown>) as Promise<ChannelLinks>;
  }

  /** A channel's viewer links, shown or hidden, in the order a viewer sees them. */
  channelLinkList(params: IdRequest): Promise<ChannelLinks> {
    return this._call("channel.link.list", params as unknown as Record<string, unknown>) as Promise<ChannelLinks>;
  }

  /** Take a viewer link off a channel for good. To take it off the page for now, set `shown` false with channel.link.set instead. */
  channelLinkRemove(params: ChannelLinkRemoveRequest): Promise<ChannelLinks> {
    return this._call("channel.link.remove", params as unknown as Record<string, unknown>) as Promise<ChannelLinks>;
  }

  /** Change a viewer link's label, address or place, or show or hide it with `shown`. Viewers watching now see the change within a few seconds. Only what is named moves. */
  channelLinkSet(params: ChannelLinkSetRequest): Promise<ChannelLinks> {
    return this._call("channel.link.set", params as unknown as Record<string, unknown>) as Promise<ChannelLinks>;
  }

  /** Every channel with its keys (as hints), what feeds it (this mixer's programme, an encoder, or an address it pulls) and how that is going, the address to publish to over each protocol it has on, and what is live on it; and which ingest ports are open and for which channels. */
  channelList(): Promise<ChannelList> {
    return this._call("channel.list", {}) as Promise<ChannelList>;
  }

  /** Remove a channel and forget its keys. Sources it made that no scene holds go with it. */
  channelRemove(params: IdRequest): Promise<ChannelRemoved> {
    return this._call("channel.remove", params as unknown as Record<string, unknown>) as Promise<ChannelRemoved>;
  }

  /** Rename a channel, switch it on or off, or change its application name, whether its streams become sources, how its key is given, which protocols it takes (rtmp, srt, whip) or RTMPS and its port, or what feeds it (`feed`: programme, encoder, or pull with a url that is never read back). A port opens when the first channel needs it and closes when the last one stops. Only what is named moves. */
  channelSet(params: ChannelSetRequest): Promise<Channel> {
    return this._call("channel.set", params as unknown as Record<string, unknown>) as Promise<Channel>;
  }

  /** A live channel stream's picture as a small JPEG in base64, {channel, stream, jpeg, width, height, at_ms}, or {pending: true, retry_after_ms} while the first keyframe is on its way. Keyframes only, about one a second, for ten seconds after an ask; nothing is decoded between asks. GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg serves the JPEG itself. */
  channelThumbnail(params: ChannelThumbnailRequest): Promise<Record<string, unknown>> {
    return this._call("channel.thumbnail", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Every codec and element in the catalogue, which of them this machine actually has, and what it would pick. */
  codecList(): Promise<Record<string, unknown>> {
    return this._call("codec.list", {}) as Promise<Record<string, unknown>>;
  }

  /** The mixer's settings: each key's value in the config file, its default, when a change to it takes effect, and which keys are waiting for a restart. Secrets say only whether one is set. */
  configGet(params: ConfigGetRequest = {}): Promise<ConfigGetResult> {
    return this._call("config.get", params as unknown as Record<string, unknown>) as Promise<ConfigGetResult>;
  }

  /** Put settings back to their defaults by taking them out of the config file. Answers like config.set. */
  configReset(params: ConfigResetRequest): Promise<ConfigSetResult> {
    return this._call("config.reset", params as unknown as Record<string, unknown>) as Promise<ConfigSetResult>;
  }

  /** Every setting config.set takes, as one JSON Schema: type, title, description, default, range or choices, and x-gmx-applies (live, next_source or restart). */
  configSchema(): Promise<Record<string, unknown>> {
    return this._call("config.schema", {}) as Promise<Record<string, unknown>>;
  }

  /** Change settings in the config file, keeping its comments. Every value is checked first and nothing is written unless all of them fit. Live keys take effect at once; the answer says which wait for the next source or a restart. */
  configSet(params: ConfigSetRequest): Promise<ConfigSetResult> {
    return this._call("config.set", params as unknown as Record<string, unknown>) as Promise<ConfigSetResult>;
  }

  /** Every method, event and type as JSON Schema. The same document as protocol.json and `godwinmix --api-info`. */
  coreApi(): Promise<Record<string, unknown>> {
    return this._call("core.api", {}) as Promise<Record<string, unknown>>;
  }

  /** The environment checks: GStreamer, the elements, the config, the disk and the ports. The same list `gmx doctor` prints. */
  coreDoctor(): Promise<Record<string, unknown>> {
    return this._call("core.doctor", {}) as Promise<Record<string, unknown>>;
  }

  /** What this core is, what it can do, and where its edges are. */
  coreInfo(): Promise<CoreInfo> {
    return this._call("core.info", {}) as Promise<CoreInfo>;
  }

  /** Stop the mixer and have it started again, when something will start it again. On a supervised core (core.info restart.possible) it answers restarting: true and exits; the programme is off air until it is back. On a core started by hand it answers restarting: false, says how to restart it, and keeps running. */
  coreRestart(): Promise<RestartAnswer> {
    return this._call("core.restart", {}) as Promise<RestartAnswer>;
  }

  /** The append only record of everything that happened, back as far as you ask. */
  coreSessionLog(params: SessionLogRequest = {}): Promise<Record<string, unknown>> {
    return this._call("core.session_log", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Stop the mixer, and with it the programme. Nothing else takes the show off air, so this is deliberately its own call. */
  coreShutdown(): Promise<Record<string, unknown>> {
    return this._call("core.shutdown", {}) as Promise<Record<string, unknown>>;
  }

  /** How long each stage of the start took, and what was over the 250 ms mark. */
  coreStartupReport(): Promise<Record<string, unknown>> {
    return this._call("core.startup_report", {}) as Promise<Record<string, unknown>>;
  }

  /** The full state: programme, every source, every output, the multiview grid, the encoder backend and any ad break. */
  coreStatus(): Promise<MixerStatus> {
    return this._call("core.status", {}) as Promise<MixerStatus>;
  }

  /** Subscribe to the event stream. WebSocket only: the core answers event/snapshot then deltas, ending every batch with event/flush. */
  coreSubscribe(params: SubscribeRequest = {}): Promise<SubscribeResult> {
    return this._call("core.subscribe", params as unknown as Record<string, unknown>) as Promise<SubscribeResult>;
  }

  /** Ask every device plugin what it can see: cameras, NDI senders, publishers. Each candidate's params are ready for source.add. */
  deviceDiscover(params: DiscoverRequest = {}): Promise<Record<string, unknown>> {
    return this._call("device.discover", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Add a live data feed: an http(s) address polled every `interval_s` (5 s at least, 30 by default, honouring ETag and Last-Modified), a ws(s) address whose messages are read as they come, or an http(s) event stream with format sse. Header values are sealed. */
  feedAdd(params: FeedAddRequest): Promise<FeedStatus> {
    return this._call("feed.add", params as unknown as Record<string, unknown>) as Promise<FeedStatus>;
  }

  /** Bind a value in a feed to a target: a source's param by path (`params.text`, `params.items`, `params.fields.headline`), a graphic's field through its update action, or a scene parameter. It writes at once if the feed has been read, and after that only when the value changes. */
  feedBindingAdd(params: BindingAddRequest): Promise<BindingStatus> {
    return this._call("feed.binding.add", params as unknown as Record<string, unknown>) as Promise<BindingStatus>;
  }

  /** Stop a binding writing, or start it again with paused false. Started again, it writes what the feed holds now. */
  feedBindingPause(params: PauseRequest): Promise<BindingStatus> {
    return this._call("feed.binding.pause", params as unknown as Record<string, unknown>) as Promise<BindingStatus>;
  }

  /** Forget a binding. What it wrote stays on air. */
  feedBindingRemove(params: FeedIdRequest): Promise<Record<string, unknown>> {
    return this._call("feed.binding.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Change a binding's selection or target. Only what is named changes, and the value is written again at once. */
  feedBindingSet(params: BindingSetRequest): Promise<BindingStatus> {
    return this._call("feed.binding.set", params as unknown as Record<string, unknown>) as Promise<BindingStatus>;
  }

  /** Every live data feed with its state (ok, failing with the reason, paused), when it was last read and last changed, and every binding with the value it last wrote. */
  feedList(): Promise<FeedList> {
    return this._call("feed.list", {}) as Promise<FeedList>;
  }

  /** Stop reading a feed, or start it again with paused false. While paused nothing is fetched and nothing is written; what was written stays on air. */
  feedPause(params: PauseRequest): Promise<FeedStatus> {
    return this._call("feed.pause", params as unknown as Record<string, unknown>) as Promise<FeedStatus>;
  }

  /** Fetch a polled feed now rather than at the end of its interval. A pushed feed that is waiting to reconnect tries at once. */
  feedRefresh(params: FeedIdRequest): Promise<FeedStatus> {
    return this._call("feed.refresh", params as unknown as Record<string, unknown>) as Promise<FeedStatus>;
  }

  /** Stop and forget a feed, its sealed headers and every binding that reads it. What they wrote stays on air until something else changes it. */
  feedRemove(params: FeedIdRequest): Promise<Record<string, unknown>> {
    return this._call("feed.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Change a feed's address, format, interval, timeout or headers. Only what is named changes; a header value of "__secret__" keeps the stored one. */
  feedSet(params: FeedSetRequest): Promise<FeedStatus> {
    return this._call("feed.set", params as unknown as Record<string, unknown>) as Promise<FeedStatus>;
  }

  /** Fetch a feed once and show what came back: its top keys, a cut down copy, and every path with an example. With `select` (and `template`, `limit`, `join`) it also shows what that picks and what a binding would write. A path that picks nothing is refused with where it stopped and the keys there. Nothing is stored and nothing is written. */
  feedTest(params: FeedTestRequest = {}): Promise<FeedTestResult> {
    return this._call("feed.test", params as unknown as Record<string, unknown>) as Promise<FeedTestResult>;
  }

  /** Hang a filter on one source or on the programme, live. */
  filterAdd(params: AddFilterRequest): Promise<FilterRecord> {
    return this._call("filter.add", params as unknown as Record<string, unknown>) as Promise<FilterRecord>;
  }

  /** Whether the cutouts are ready: how many are still opening their model,              and so draw nothing of the camera, and how many cut the person out. */
  filterCutout(): Promise<CutoutReadiness> {
    return this._call("filter.cutout", {}) as Promise<CutoutReadiness>;
  }

  /** Every filter in place, with what it is and where it sits. */
  filterList(): Promise<FilterListing> {
    return this._call("filter.list", {}) as Promise<FilterListing>;
  }

  /** Take a filter out of the pipeline. */
  filterRemove(params: FilterIdRequest): Promise<FilterRemoved> {
    return this._call("filter.remove", params as unknown as Record<string, unknown>) as Promise<FilterRemoved>;
  }

  /** Change a filter's settings in place. A filter that cannot take the change while running says so rather than being restarted behind your back. */
  filterSet(params: SetFilterRequest): Promise<FilterRecord> {
    return this._call("filter.set", params as unknown as Record<string, unknown>) as Promise<FilterRecord>;
  }

  /** Choose the transition a take uses when it names none, for one scene or for every take. */
  fxAssign(params: FxAssignRequest = {}): Promise<FxAssignments> {
    return this._call("fx.assign", params as unknown as Record<string, unknown>) as Promise<FxAssignments>;
  }

  /** Play an effect over the programme once: drawn on top of whatever is on air until its clip ends. */
  fxFire(params: FxFireRequest): Promise<FxFired> {
    return this._call("fx.fire", params as unknown as Record<string, unknown>) as Promise<FxFired>;
  }

  /** Import a transition or effect from a file, a folder or a zip on the mixer's machine, measuring what it is and where it covers the picture. */
  fxImport(params: FxImportRequest): Promise<FxImported> {
    return this._call("fx.import", params as unknown as Record<string, unknown>) as Promise<FxImported>;
  }

  /** The imported transitions and effects, with what each is and whether it runs on the GPU here. */
  fxList(params: FxListRequest = {}): Promise<FxList> {
    return this._call("fx.list", params as unknown as Record<string, unknown>) as Promise<FxList>;
  }

  /** A moving preview of an item: twelve frames side by side in one JPEG, made once and kept. */
  fxPreview(params: FxNameRequest): Promise<FxPreview> {
    return this._call("fx.preview", params as unknown as Record<string, unknown>) as Promise<FxPreview>;
  }

  /** Delete an imported item from the library. The starter set cannot be deleted. */
  fxRemove(params: FxNameRequest): Promise<Record<string, unknown>> {
    return this._call("fx.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Change an imported item: its blend, its cut point, its length, whether it is a transition or an effect. */
  fxSet(params: FxSetRequest): Promise<FxEntry> {
    return this._call("fx.set", params as unknown as Record<string, unknown>) as Promise<FxEntry>;
  }

  /** Copy an item, shipped ones included, under a new name. */
  galleryDuplicate(params: GalleryDuplicateRequest = {}): Promise<GallerySaved> {
    return this._call("gallery.duplicate", params as unknown as Record<string, unknown>) as Promise<GallerySaved>;
  }

  /** Change an item's name, tags, description, zone or the values it fills its fields with. */
  galleryEdit(params: GalleryEditRequest = {}): Promise<GallerySaved> {
    return this._call("gallery.edit", params as unknown as Record<string, unknown>) as Promise<GallerySaved>;
  }

  /** Write gallery items to one zip on the mixer, to carry a look to another mixer. */
  galleryExport(params: GalleryExportRequest = {}): Promise<GalleryExported> {
    return this._call("gallery.export", params as unknown as Record<string, unknown>) as Promise<GalleryExported>;
  }

  /** Take files into the gallery: a gallery zip, an SVG, an HTML page or folder, an OGraf package, a picture or a clip. Each is checked; refused ones say why and how to fix them. */
  galleryImport(params: GalleryImportRequest = {}): Promise<GalleryImported> {
    return this._call("gallery.import", params as unknown as Record<string, unknown>) as Promise<GalleryImported>;
  }

  /** The Graphics gallery: every lower third, background, ticker, bug, title card, page, clip and virtual set, made here or shipped, with what each is and where it goes. */
  galleryList(params: GalleryListRequest = {}): Promise<GalleryList> {
    return this._call("gallery.list", params as unknown as Record<string, unknown>) as Promise<GalleryList>;
  }

  /** Add a gallery item to a scene in its zone (a lower third low on the left, a background under everything, a bug in the corner), hidden until gallery.show. A set becomes a new scene. */
  galleryPlace(params: GalleryPlaceRequest = {}): Promise<GalleryPlaced> {
    return this._call("gallery.place", params as unknown as Record<string, unknown>) as Promise<GalleryPlaced>;
  }

  /** A picture of a gallery item as it would land on the canvas, transparent parts over a checkerboard, drawn on demand. */
  galleryPreview(params: GalleryPreviewRequest = {}): Promise<GalleryPreview> {
    return this._call("gallery.preview", params as unknown as Record<string, unknown>) as Promise<GalleryPreview>;
  }

  /** Delete a saved item and its files. Refused while a source shows it. */
  galleryRemove(params: GalleryIdRequest = {}): Promise<Record<string, unknown>> {
    return this._call("gallery.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Save a graphic of any kind into the gallery with a name, tags and a description: an SVG template, an HTML page, a picture or clip, a ticker or text, or a virtual set. */
  gallerySave(params: GallerySaveRequest = {}): Promise<GallerySaved> {
    return this._call("gallery.save", params as unknown as Record<string, unknown>) as Promise<GallerySaved>;
  }

  /** Show a placed gallery item on air, or hide it, taking its scene when that scene is not on air. For a set, take its scene. */
  galleryShow(params: GalleryShowRequest = {}): Promise<GalleryShown> {
    return this._call("gallery.show", params as unknown as Record<string, unknown>) as Promise<GalleryShown>;
  }

  /** Measure this machine's encoders again, in the background, a few seconds of every core. Refused while anything is on air unless `confirm` is true. */
  governorCalibrate(params: CalibrateRequest = {}): Promise<CalibrateResult> {
    return this._call("governor.calibrate", params as unknown as Record<string, unknown>) as Promise<CalibrateResult>;
  }

  /** The resource governor: when this machine was measured, what is in use and free on the CPU and each GPU encoder, and what was shed to keep the programme whole. */
  governorStatus(): Promise<GovernorStatus> {
    return this._call("governor.status", {}) as Promise<GovernorStatus>;
  }

  /** Even the NVIDIA cards out: move the fewest channels placed by gpu auto from the busiest card to the idlest, by the work the governor holds on each. A channel placed by auto stays on its card while it runs, so this is the only thing that moves one, and each move restarts its encode. only limits it to some shows or channels; dry_run answers the moves and makes none. A station answers it. */
  gpuRebalance(params: GpuRebalanceRequest = {}): Promise<GpuRebalance> {
    return this._call("gpu.rebalance", params as unknown as Record<string, unknown>) as Promise<GpuRebalance>;
  }

  /** Every NVIDIA GPU on this machine: encoder, decoder and 3D use, video memory, encoder sessions, temperature, power and clocks, now and over the last two minutes, and from a station the shows and channels converting on each. Read once a second from NVML or nvidia-smi while a client keeps asking, and not at all otherwise. No GPUs, and a note, on a machine without one. */
  gpuStatus(params: GpuStatusRequest = {}): Promise<GpuStatus> {
    return this._call("gpu.status", params as unknown as Record<string, unknown>) as Promise<GpuStatus>;
  }

  /** Invite a guest: a link with a key of its own that publishes only this guest's camera and microphone, as the source guest-<id>, and plays only this guest's return, the programme picture with everyone's sound but theirs. Answers the link and a QR code. It lasts a day unless expires_in_secs says otherwise. */
  guestInviteCreate(params: InviteCreateRequest): Promise<InviteCreated> {
    return this._call("guest.invite.create", params as unknown as Record<string, unknown>) as Promise<InviteCreated>;
  }

  /** An invite's link and QR code again, to copy or show. */
  guestInviteLink(params: InviteIdRequest): Promise<InviteLink> {
    return this._call("guest.invite.link", params as unknown as Record<string, unknown>) as Promise<InviteLink>;
  }

  /** Every invite, without its key: the guest's name, when it runs out, whether they are invited, joining, live or gone, their source and return bus, and talkback. */
  guestInviteList(): Promise<GuestList> {
    return this._call("guest.invite.list", {}) as Promise<GuestList>;
  }

  /** Take an invite back. The guest's stream and return end at once, their source leaves every scene, and the link lets nobody in again. */
  guestInviteRevoke(params: InviteIdRequest): Promise<InviteRevoked> {
    return this._call("guest.invite.revoke", params as unknown as Record<string, unknown>) as Promise<InviteRevoked>;
  }

  /** Talk to one guest, or every guest that has joined, off air: on adds the talkback source to their return, off takes it out. The talkback source is kept muted on the programme. source picks another input to talk with. */
  guestTalkbackSet(params: TalkbackRequest): Promise<GuestList> {
    return this._call("guest.talkback.set", params as unknown as Record<string, unknown>) as Promise<GuestList>;
  }

  /** Add channels: each a direct show with its input (UDP or RTP multicast or unicast MPEG-TS with a program, SRT, RTMP, RTSP, HLS or a file, and a backup), a profile (copy, a built in or saved one, or custom), its HLS output and any pushes. Checked and priced by show.add_many's dry run first; with dry_run nothing is made. Kept by the station across restarts. */
  headendChannelAdd(params: ChannelAddRequest2): Promise<ChannelChange> {
    return this._call("headend.channel.add", params as unknown as Record<string, unknown>) as Promise<ChannelChange>;
  }

  /** The same change to many channels at once: a profile (or custom settings), enabled, or the network card every multicast input joins on. */
  headendChannelBulk(params: ChannelBulkRequest): Promise<ChannelChange> {
    return this._call("headend.channel.bulk", params as unknown as Record<string, unknown>) as Promise<ChannelChange>;
  }

  /** Give channels taken over from the followed Flussonic config back to it: the station stops keeping them and runs them as the file says. */
  headendChannelFollow(params: ChannelNames): Promise<ChannelChange> {
    return this._call("headend.channel.follow", params as unknown as Record<string, unknown>) as Promise<ChannelChange>;
  }

  /** Every headend channel: the ones the station keeps (set up here, or imported), then the streams of the Flussonic config it follows, each with its input, profile, HLS settings, outputs and the show it runs as. Also every transcode profile, built in and saved, and the video encoders this machine has. */
  headendChannelList(): Promise<HeadendSetup> {
    return this._call("headend.channel.list", {}) as Promise<HeadendSetup>;
  }

  /** Remove channels and their shows. A stream of the followed Flussonic config is hidden from it, not deleted from the file; headend.channel.follow brings it back. */
  headendChannelRemove(params: ChannelNames): Promise<ChannelChange> {
    return this._call("headend.channel.remove", params as unknown as Record<string, unknown>) as Promise<ChannelChange>;
  }

  /** Replace one channel whole. Only a change of input, profile or outputs makes its show again; a title or enabled moves in place. A stream of the followed Flussonic config is taken over: the station keeps it from then on and the file's later edits to it are not applied until headend.channel.follow. */
  headendChannelUpdate(params: ChannelUpdateRequest): Promise<ChannelChange> {
    return this._call("headend.channel.update", params as unknown as Record<string, unknown>) as Promise<ChannelChange>;
  }

  /** The channels the station keeps, written in Flussonic's config language, with a note for each setting Flussonic has no word for. */
  headendExport(): Promise<HeadendExport> {
    return this._call("headend.export", {}) as Promise<HeadendExport>;
  }

  /** Make a Flussonic config into headend channels the station keeps, one per stream, each a show without compositing with its input, one HLS output and the transcoder line as its rendition, editable afterwards like any channel set up here. Takes the config's text or a path on the station's machine. A dry run, the default, answers the report (every stream, every line not carried, what the shows would cost) and makes nothing. */
  headendImport(params: HeadendImportRequest = {}): Promise<HeadendImportReport> {
    return this._call("headend.import", params as unknown as Record<string, unknown>) as Promise<HeadendImportReport>;
  }

  /** Remove a saved profile. One some channel takes is refused unless move_to names the profile those channels take instead. */
  headendProfileRemove(params: ProfileRemoveRequest): Promise<ProfileChange> {
    return this._call("headend.profile.remove", params as unknown as Record<string, unknown>) as Promise<ProfileChange>;
  }

  /** Save a transcode profile (codec, size and fit, bitrate, keyframes, deinterlace, the encoder on the GPU or the CPU, sound codec, bitrate and tracks), new or changed. Every channel that takes it follows the change. */
  headendProfileSave(params: ProfileSaveRequest): Promise<ProfileChange> {
    return this._call("headend.profile.save", params as unknown as Record<string, unknown>) as Promise<ProfileChange>;
  }

  /** Listen to a multiplex (a multicast group and port, and the card) for a few seconds and list its programs: number, name and provider from the SDT, the PMT's streams, and the picture size, frame rate, sound codecs, channels and languages each one sent. Then add the ones wanted with headend.channel.add. */
  headendScan(params: ScanRequest): Promise<ScanResult> {
    return this._call("headend.scan", params as unknown as Record<string, unknown>) as Promise<ScanResult>;
  }

  /** Whether this station follows a Flussonic config, which file, where Flussonic's URLs and API answer, and how many of its streams run as shows. */
  headendStatus(): Promise<HeadendStatus> {
    return this._call("headend.status", {}) as Promise<HeadendStatus>;
  }

  /** A viewer link to one HLS output that stops working after a time, and can be held to one address. */
  hlsSign(params: SignRequest): Promise<SignedLink> {
    return this._call("hls.sign", params as unknown as Record<string, unknown>) as Promise<SignedLink>;
  }

  /** Raise GStreamer's own debug categories for a while, then let them fall back on their own. */
  logGst(params: LogGstRequest): Promise<LogGstResult> {
    return this._call("log.gst", params as unknown as Record<string, unknown>) as Promise<LogGstResult>;
  }

  /** Every log level override in force, and the GStreamer categories still raised. */
  logLevels(): Promise<Record<string, unknown>> {
    return this._call("log.levels", {}) as Promise<Record<string, unknown>>;
  }

  /** Change one instance's or one module's log level while the mixer runs. */
  logSet(params: LogSetRequest): Promise<Record<string, unknown>> {
    return this._call("log.set", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Import a .cube, .3dl or PNG LUT from the mixer's machine or the media library into the LUT library. */
  lutImport(params: LutImportRequest): Promise<LutImported> {
    return this._call("lut.import", params as unknown as Record<string, unknown>) as Promise<LutImported>;
  }

  /** Every LUT the mixer has (camera conversions, built in looks, imported ones) and the saved presets. */
  lutList(params: LutListRequest = {}): Promise<LutList> {
    return this._call("lut.list", params as unknown as Record<string, unknown>) as Promise<LutList>;
  }

  /** Delete a saved preset. */
  lutPresetRemove(params: LutNameRequest): Promise<Record<string, unknown>> {
    return this._call("lut.preset.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Save a look under a name: a LUT, how much of it, and a colour correction before it. */
  lutPresetSave(params: LutPreset): Promise<LutPreset> {
    return this._call("lut.preset.save", params as unknown as Record<string, unknown>) as Promise<LutPreset>;
  }

  /** Small JPEG pictures of looks on a source, or on a test card, for a picker. */
  lutPreview(params: LutPreviewRequest = {}): Promise<LutPreviews> {
    return this._call("lut.preview", params as unknown as Record<string, unknown>) as Promise<LutPreviews>;
  }

  /** Delete an imported LUT. The built in ones cannot be deleted. */
  lutRemove(params: LutNameRequest): Promise<Record<string, unknown>> {
    return this._call("lut.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** The machine itself: its name, cores, CPU use of every process, memory, how long it and this process have been up, and its load average. */
  machineStatus(): Promise<MachineStatus> {
    return this._call("machine.status", {}) as Promise<MachineStatus>;
  }

  /** Transcode a library file to a web safe copy, in the background. */
  mediaConvert(params: NameRequest): Promise<ConversionState> {
    return this._call("media.convert", params as unknown as Record<string, unknown>) as Promise<ConversionState>;
  }

  /** Make a folder in the media library, inside another when the name has a / in it. */
  mediaFolderAdd(params: MediaFolderAddRequest = {}): Promise<Record<string, unknown>> {
    return this._call("media.folder.add", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Every folder in the media library with how many files are in it, and every tag in use. */
  mediaFolderList(): Promise<MediaFolders> {
    return this._call("media.folder.list", {}) as Promise<MediaFolders>;
  }

  /** Rename a media folder, move it into another folder or to the top, or both. Sources using its files follow. */
  mediaFolderMove(params: MediaFolderMoveRequest = {}): Promise<MediaMoved> {
    return this._call("media.folder.move", params as unknown as Record<string, unknown>) as Promise<MediaMoved>;
  }

  /** Remove a media folder, moving what is in it up a level or to the top first. No file is deleted. */
  mediaFolderRemove(params: MediaFolderRemoveRequest = {}): Promise<MediaMoved> {
    return this._call("media.folder.remove", params as unknown as Record<string, unknown>) as Promise<MediaMoved>;
  }

  /** The clips in the library, with durations, whether each has audio, its folder and its tags.              Narrow it by folder, tag or words. */
  mediaList(params: MediaListRequest = {}): Promise<MediaListing> {
    return this._call("media.list", params as unknown as Record<string, unknown>) as Promise<MediaListing>;
  }

  /** Move library files into another folder, or rename one, on disk. Sources using them follow. */
  mediaMove(params: MediaMoveRequest = {}): Promise<MediaMoved> {
    return this._call("media.move", params as unknown as Record<string, unknown>) as Promise<MediaMoved>;
  }

  /** Delete a library file and its converted copy. Refused while it is a live source. */
  mediaRemove(params: NameRequest): Promise<Record<string, unknown>> {
    return this._call("media.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Change the tags of one library file or several: replace them, add some, or take some off. */
  mediaTag(params: MediaTagRequest = {}): Promise<MediaTagged[]> {
    return this._call("media.tag", params as unknown as Record<string, unknown>) as Promise<MediaTagged[]>;
  }

  /** Stream a file into the library. HTTP only: the body is the file. */
  mediaUpload(): Promise<Record<string, unknown>> {
    return this._call("media.upload", {}) as Promise<Record<string, unknown>>;
  }

  /** Let phones and other computers on the same network reach this mixer (enabled: true), or keep it to this computer (false). The address is fixed while the mixer runs, so this restarts it on the same port and the programme is off air for a few seconds: under the desktop app, or under a supervisor when the address comes from the config file. Otherwise it answers restarting: false and says why. Refused on a mixer with no control token. */
  networkShare(params: NetworkShareRequest): Promise<RestartAnswer> {
    return this._call("network.share", params as unknown as Record<string, unknown>) as Promise<RestartAnswer>;
  }

  /** Look for nodes on the local network over mDNS. A network without multicast finds nothing and the [nodes] table in the config is the way there. */
  nodeDiscover(params: DiscoverRequest2 = {}): Promise<DiscoverAnswer> {
    return this._call("node.discover", params as unknown as Record<string, unknown>) as Promise<DiscoverAnswer>;
  }

  /** Mint a one time enrolment token for a node. The answer carries the command to run on the other machine. The token is good for one enrolment and expires. */
  nodeEnrol(params: EnrolRequest): Promise<Record<string, unknown>> {
    return this._call("node.enrol", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** One node: its clock offset, how long since its last heartbeat, the plugins it has, and the instances it is hosting. */
  nodeGet(params: NodeName): Promise<NodeView> {
    return this._call("node.get", params as unknown as Record<string, unknown>) as Promise<NodeView>;
  }

  /** Every node this core knows about: the ones connected now, the ones that have gone quiet, and the ones the config expects that have never dialled in. */
  nodeList(): Promise<NodeListing> {
    return this._call("node.list", {}) as Promise<NodeListing>;
  }

  /** Forget a node. Its bridge is closed, every token minted for a plugin on it is revoked, and its certificate stops working. Sources placed on it go to the slate until they are moved or the node enrols again. */
  nodeRemove(params: NodeName): Promise<Record<string, unknown>> {
    return this._call("node.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Send the programme to another destination. The encoder is shared, so adding one costs nothing on air. */
  outputAdd(params: AddOutputRequest): Promise<OutputStatus> {
    return this._call("output.add", params as unknown as Record<string, unknown>) as Promise<OutputStatus>;
  }

  /** One destination. */
  outputGet(params: IdRequest): Promise<OutputStatus> {
    return this._call("output.get", params as unknown as Record<string, unknown>) as Promise<OutputStatus>;
  }

  /** Every destination, with its state, reconnect count and how much is buffered. */
  outputList(): Promise<OutputStatus[]> {
    return this._call("output.list", {}) as Promise<OutputStatus[]>;
  }

  /** Drop and re-establish one destination's connection now, without waiting for its reconnect policy. */
  outputReconnect(params: IdRequest): Promise<OutputStatus> {
    return this._call("output.reconnect", params as unknown as Record<string, unknown>) as Promise<OutputStatus>;
  }

  /** Stop sending to a destination and forget it. Other outputs are unaffected. */
  outputRemove(params: IdRequest): Promise<Record<string, unknown>> {
    return this._call("output.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Change a destination in place: a new address with a new stream key, a new reconnect policy, a deeper outage buffer. The address is write only, so a client that only wants the buffer never has to hold the key. */
  outputSet(params: SetOutputRequest): Promise<OutputStatus> {
    return this._call("output.set", params as unknown as Record<string, unknown>) as Promise<OutputStatus>;
  }

  /** Send to a stopped destination again, with the address and key it kept. */
  outputStart(params: IdRequest): Promise<OutputStatus> {
    return this._call("output.start", params as unknown as Record<string, unknown>) as Promise<OutputStatus>;
  }

  /** Stop sending the programme to one destination and keep it, address, key and all, for output.start. Viewers on that platform see the stream end. */
  outputStop(params: IdRequest): Promise<OutputStatus> {
    return this._call("output.stop", params as unknown as Record<string, unknown>) as Promise<OutputStatus>;
  }

  /** Make one new folder inside a folder path.list shows, and list it. A folder that is already there is listed rather than refused. */
  pathCreate(params: PathCreateRequest): Promise<PathListing> {
    return this._call("path.create", params as unknown as Record<string, unknown>) as Promise<PathListing>;
  }

  /** The folders in one folder on the mixer, on any drive, and whether each is writable, for a folder picker. The roots offer home, the mixer's own folders and each drive or mounted volume. Files and hidden folders are never shown. */
  pathList(params: PathListRequest = {}): Promise<PathListing> {
    return this._call("path.list", params as unknown as Record<string, unknown>) as Promise<PathListing>;
  }

  /** The clock every pipeline is running against, and how far each one has got. */
  pipelineClock(): Promise<Record<string, unknown>> {
    return this._call("pipeline.clock", {}) as Promise<Record<string, unknown>>;
  }

  /** One pipeline as a graphviz graph: every element, every pad and the caps negotiated between them. */
  pipelineDot(params: PipelineRequest = {}): Promise<PipelineDot> {
    return this._call("pipeline.dot", params as unknown as Record<string, unknown>) as Promise<PipelineDot>;
  }

  /** How much delay one pipeline is carrying, and which stage put it there. */
  pipelineLatency(params: PipelineRequest = {}): Promise<Record<string, unknown>> {
    return this._call("pipeline.latency", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Every pipeline running right now, by the name the other pipeline methods accept. */
  pipelineList(): Promise<Record<string, unknown>> {
    return this._call("pipeline.list", {}) as Promise<Record<string, unknown>>;
  }

  /** Every queue in one pipeline with how full it is, fullest first. A queue that stays full is where the trouble is. */
  pipelineQueues(params: PipelineRequest = {}): Promise<Record<string, unknown>> {
    return this._call("pipeline.queues", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Install a plugin, while live, from any source form: a GitHub release (owner/repo), a git URL, cargo:, npm:, pypi:, a local directory, or a bare name looked up in the marketplaces this mixer knows. The signature and the api level are checked before anything is copied. */
  pluginAdd(params: AddPluginRequest): Promise<PluginRecord> {
    return this._call("plugin.add", params as unknown as Record<string, unknown>) as Promise<PluginRecord>;
  }

  /** One plugin in full: its manifest, the settings schema of every provide, and the description from each SKILL.md. */
  pluginDescribe(params: PluginName): Promise<PluginDescription> {
    return this._call("plugin.describe", params as unknown as Record<string, unknown>) as Promise<PluginDescription>;
  }

  /** Turn a plugin off without uninstalling it. It registers nothing and runs no process until it is enabled again. */
  pluginDisable(params: PluginName): Promise<PluginRecord> {
    return this._call("plugin.disable", params as unknown as Record<string, unknown>) as Promise<PluginRecord>;
  }

  /** Turn a plugin back on. It registers what it declares and its instances start. */
  pluginEnable(params: PluginName): Promise<PluginRecord> {
    return this._call("plugin.enable", params as unknown as Record<string, unknown>) as Promise<PluginRecord>;
  }

  /** Every plugin the marketplaces list, once each, with its pictures, stars, downloads and tier, whether it is installed here, and whether it runs on this machine. Install one by passing its `install` to plugin.add. The community index is read by default; a copy younger than ten minutes is used as it is, and the last copy is used when the network is not there. */
  pluginGallery(params: GalleryRequest = {}): Promise<Gallery> {
    return this._call("plugin.gallery", params as unknown as Record<string, unknown>) as Promise<Gallery>;
  }

  /** Every plugin installed, with what it provides and what each running instance is costing in cpu, memory, latency, dropped buffers and restarts. */
  pluginList(): Promise<PluginListing> {
    return this._call("plugin.list", {}) as Promise<PluginListing>;
  }

  /** Read a plugin's directory again and swap its running instances one at a time, with the freeze frame covering each. */
  pluginReload(params: PluginName): Promise<PluginRecord> {
    return this._call("plugin.reload", params as unknown as Record<string, unknown>) as Promise<PluginRecord>;
  }

  /** Uninstall a plugin and unwind everything it registered: its provides, its tools, its panels, its hooks and its discovery matchers. */
  pluginRemove(params: PluginName): Promise<PluginRemoved> {
    return this._call("plugin.remove", params as unknown as Record<string, unknown>) as Promise<PluginRemoved>;
  }

  /** Search every marketplace this mixer knows for a plugin, by name, description or kind. Answers what `gmx plugin add <name>` would install. */
  pluginSearch(params: SearchRequest = {}): Promise<SearchResults> {
    return this._call("plugin.search", params as unknown as Record<string, unknown>) as Promise<SearchResults>;
  }

  /** A plugin's settings as they stand, with its schema beside them. */
  pluginSettingsGet(params: PluginName): Promise<PluginSettings> {
    return this._call("plugin.settings.get", params as unknown as Record<string, unknown>) as Promise<PluginSettings>;
  }

  /** Change a plugin's settings. A plugin that cannot take a change while running says so rather than being restarted behind your back. */
  pluginSettingsSet(params: SetSettingsRequest): Promise<PluginSettings> {
    return this._call("plugin.settings.set", params as unknown as Record<string, unknown>) as Promise<PluginSettings>;
  }

  /** Per instance cpu, memory, media latency, dropped buffers and restarts, refreshed once a second. */
  pluginStats(): Promise<StatsListing> {
    return this._call("plugin.stats", {}) as Promise<StatsListing>;
  }

  /** Fetch a newer build of a plugin, install it beside the one that is running, and prove it starts. A build that does not answer `initialize` within ten seconds is rolled back and the plugin that was working stays working. */
  pluginUpdate(params: UpdatePluginRequest): Promise<PluginUpdated> {
    return this._call("plugin.update", params as unknown as Record<string, unknown>) as Promise<PluginUpdated>;
  }

  /** Every client connected to /rpc: its client id, token, label, device, the scene it says it is editing and when it connected. `you` marks the caller. */
  presenceList(): Promise<PresenceList> {
    return this._call("presence.list", {}) as Promise<PresenceList>;
  }

  /** Tell everybody else which scene this connection is editing, or none, and optionally a name for the device. Changes nothing on air. */
  presenceSet(params: PresenceSetRequest = {}): Promise<PresenceList> {
    return this._call("presence.set", params as unknown as Record<string, unknown>) as Promise<PresenceList>;
  }

  /** Put a preset on this core: its config, its scenes, its layout, its theme and its gallery mode. Pass dry_run to get the plan and write nothing. */
  presetApply(params: ApplyRequest): Promise<ApplyResult> {
    return this._call("preset.apply", params as unknown as Record<string, unknown>) as Promise<ApplyResult>;
  }

  /** Every preset this core can apply: the six built in, plus anything installed beside the binary or under ~/.godwinmix/presets. */
  presetList(): Promise<Record<string, unknown>> {
    return this._call("preset.list", {}) as Promise<Record<string, unknown>>;
  }

  /** Turn this core's working setup into a preset directory somebody else can apply. Stream keys and the control token are replaced with placeholders. */
  presetSave(params: SaveRequest): Promise<Record<string, unknown>> {
    return this._call("preset.save", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Give up a raw frame socket. The socket goes when the last holder closes it. */
  previewClose(params: PreviewOpenRequest): Promise<PreviewClosed> {
    return this._call("preview.close", params as unknown as Record<string, unknown>) as Promise<PreviewClosed>;
  }

  /** Open a raw frame socket on this machine for a source or the programme, and answer with its path. No encode anywhere: a client on the same host reads the frames the mixer already has. Close it with preview.close. */
  previewOpen(params: PreviewOpenRequest): Promise<PreviewSocket> {
    return this._call("preview.open", params as unknown as Record<string, unknown>) as Promise<PreviewSocket>;
  }

  /** What is on air, the programme running time, and what revert would go back to. */
  programGet(): Promise<ProgramState> {
    return this._call("program.get", {}) as Promise<ProgramState>;
  }

  /** One call to put a web page on air: add the page, add the destination, and take the page as soon as it renders. */
  programGolive(params: GoLiveRequest): Promise<GoLiveResult> {
    return this._call("program.golive", params as unknown as Record<string, unknown>) as Promise<GoLiveResult>;
  }

  /** The last hundred takes, newest first, with the token that asked for each. */
  programHistory(params: HistoryRequest = {}): Promise<TakeRecord[]> {
    return this._call("program.history", params as unknown as Record<string, unknown>) as Promise<TakeRecord[]>;
  }

  /** The downstream keys on air, bottom first. */
  programKeyList(): Promise<KeyListing> {
    return this._call("program.key.list", {}) as Promise<KeyListing>;
  }

  /** Put a scene on air as a downstream key, above whatever is taken, or take it off. */
  programKeySet(params: KeySetRequest): Promise<KeyListing> {
    return this._call("program.key.set", params as unknown as Record<string, unknown>) as Promise<KeyListing>;
  }

  /** Take back to the shot before this one. */
  programRevert(): Promise<ProgramState> {
    return this._call("program.revert", {}) as Promise<ProgramState>;
  }

  /** Put a scene or a source on programme. The cut is instant and the outgoing stream is not disturbed. */
  programTake(params: TakeRequest = {}): Promise<ProgramState> {
    return this._call("program.take", params as unknown as Record<string, unknown>) as Promise<ProgramState>;
  }

  /** What is on air as a small JPEG in base64, {jpeg, width, height, at_ms}, or {pending: true} while the first picture is on its way. An ask keeps one picture a second coming for ten seconds; nothing runs between asks. */
  programThumbnail(params: ThumbnailRequest = {}): Promise<Record<string, unknown>> {
    return this._call("program.thumbnail", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Every transition a take may name on this core, with the params each reads, and what an item's enter and exit may be. */
  programTransitions(): Promise<TransitionCatalogue> {
    return this._call("program.transitions", {}) as Promise<TransitionCatalogue>;
  }

  /** This mixer as one project file: settings, sources, outputs and renditions, channels, scenes, the page's layout, and its clips by name and size. Keys only with include_secrets. */
  projectExport(params: ExportRequest = {}): Promise<Record<string, unknown>> {
    return this._call("project.export", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Open a project file: answers with what it would change (dry_run is true unless false is sent), then replaces this mixer's setup or merges beside it. Says which settings wait for a restart. */
  projectImport(params: ImportRequest): Promise<Report> {
    return this._call("project.import", params as unknown as Record<string, unknown>) as Promise<Report>;
  }

  /** The prompter now: the script on it, its rows and markers, the position at at_ms on the mixer's clock, the speed in rows a second, whether it plays, and the look. */
  prompterGet(): Promise<PrompterState> {
    return this._call("prompter.get", {}) as Promise<PrompterState>;
  }

  /** Put a script on the prompter, at the top and paused unless play is true. */
  prompterLoad(params: LoadRequest): Promise<PrompterState> {
    return this._call("prompter.load", params as unknown as Record<string, unknown>) as Promise<PrompterState>;
  }

  /** Stop the prompter where it is. */
  prompterPause(): Promise<PrompterState> {
    return this._call("prompter.pause", {}) as Promise<PrompterState>;
  }

  /** Start the prompter scrolling, at speed when given. From the end it starts again at the top. */
  prompterPlay(params: PlayRequest = {}): Promise<PrompterState> {
    return this._call("prompter.play", params as unknown as Record<string, unknown>) as Promise<PrompterState>;
  }

  /** The script on the prompter broken into rows at line_chars, the unit every position is counted in. A screen asks again when updated_ms or line_chars changes. */
  prompterRows(): Promise<RowsAnswer> {
    return this._call("prompter.rows", {}) as Promise<RowsAnswer>;
  }

  /** One prompter script with its text. */
  prompterScriptGet(params: ScriptIdRequest): Promise<Script> {
    return this._call("prompter.script.get", params as unknown as Record<string, unknown>) as Promise<Script>;
  }

  /** Every prompter script kept on the station, with its title, size and markers, and which one is on the prompter. Without the text. */
  prompterScriptList(): Promise<ScriptList> {
    return this._call("prompter.script.list", {}) as Promise<ScriptList>;
  }

  /** Forget a prompter script. When it is on the prompter the screens go empty. */
  prompterScriptRemove(params: ScriptIdRequest): Promise<ScriptChanged> {
    return this._call("prompter.script.remove", params as unknown as Record<string, unknown>) as Promise<ScriptChanged>;
  }

  /** Make a prompter script or replace the one with the same id. A line starting with # is a marker; *word* is italic and **word** bold. Saving the script on the prompter changes every screen at once and keeps the place. */
  prompterScriptSave(params: ScriptSaveRequest): Promise<Script> {
    return this._call("prompter.script.save", params as unknown as Record<string, unknown>) as Promise<Script>;
  }

  /** Move the prompter: to a row, to a fraction of the way through, to a marker by name or number, a number of markers on or back (step), or a number of rows (by). */
  prompterSeek(params: SeekRequest = {}): Promise<PrompterState> {
    return this._call("prompter.seek", params as unknown as Record<string, unknown>) as Promise<PrompterState>;
  }

  /** Change how the text looks on every screen: line_chars (the text size, as characters a row), margin, mirror and the cue line. Only what is named changes. */
  prompterSet(params: LookRequest = {}): Promise<PrompterState> {
    return this._call("prompter.set", params as unknown as Record<string, unknown>) as Promise<PrompterState>;
  }

  /** Set the speed in rows a second (speed), or change it (by). Negative scrolls back. The screens carry on from where they are, so it can be sent as often as wanted. */
  prompterSpeed(params: SpeedRequest = {}): Promise<PrompterState> {
    return this._call("prompter.speed", params as unknown as Record<string, unknown>) as Promise<PrompterState>;
  }

  /** What the planner built for every output that asked for a rendition: each node, what it serves, which encoder and why, and the totals. */
  renditionPlan(params: PlanRequest = {}): Promise<PlanView> {
    return this._call("rendition.plan", params as unknown as Record<string, unknown>) as Promise<PlanView>;
  }

  /** Every rendition preset, priced on this machine by the governor. One this machine cannot make says so, with why. */
  renditionPresets(): Promise<PresetsResult> {
    return this._call("rendition.presets", {}) as Promise<PresetsResult>;
  }

  /** Forget a replay event. The recording it pointed at is not touched. */
  replayEventDelete(params: EventIdRequest): Promise<EventIdRequest> {
    return this._call("replay.event.delete", params as unknown as Record<string, unknown>) as Promise<EventIdRequest>;
  }

  /** Every replay event, oldest first. */
  replayEventList(): Promise<EventList> {
    return this._call("replay.event.list", {}) as Promise<EventList>;
  }

  /** Give a replay event a name. */
  replayEventRename(params: EventRenameRequest): Promise<ReplayEvent> {
    return this._call("replay.event.rename", params as unknown as Record<string, unknown>) as Promise<ReplayEvent>;
  }

  /** Whether replay is on, each angle's buffer depth and size, and every event. */
  replayGet(): Promise<ReplayStatus> {
    return this._call("replay.get", {}) as Promise<ReplayStatus>;
  }

  /** Set an in point (now, or `seconds` ago) or an out point, or make an event of the last `seconds`. */
  replayMark(params: MarkRequest = {}): Promise<ReplayEvent> {
    return this._call("replay.mark", params as unknown as Record<string, unknown>) as Promise<ReplayEvent>;
  }

  /** Play an event, or the last seconds of an angle, on a replay source, added if it is not there. */
  replayPlay(params: PlayRequest2 = {}): Promise<PlayStatus> {
    return this._call("replay.play", params as unknown as Record<string, unknown>) as Promise<PlayStatus>;
  }

  /** Write an event, or the whole buffer of one angle, to an MP4 in the media folder, without encoding it again. */
  replaySave(params: SaveRequest2 = {}): Promise<SaveStatus> {
    return this._call("replay.save", params as unknown as Record<string, unknown>) as Promise<SaveStatus>;
  }

  /** Change a playing replay's angle or speed, from the frame it is on. */
  replaySet(params: ReplaySetRequest = {}): Promise<PlayStatus> {
    return this._call("replay.set", params as unknown as Record<string, unknown>) as Promise<PlayStatus>;
  }

  /** Record these angles, each the last `seconds`. Called again, it changes them in place. */
  replayStart(params: ReplayConfig = {}): Promise<ReplayStatus> {
    return this._call("replay.start", params as unknown as Record<string, unknown>) as Promise<ReplayStatus>;
  }

  /** Stop recording, free every buffer and forget every event. */
  replayStop(): Promise<ReplayStatus> {
    return this._call("replay.stop", {}) as Promise<ReplayStatus>;
  }

  /** Make an empty scene, or one built from a set of sources. */
  sceneAdd(params: AddSceneRequest): Promise<SceneView> {
    return this._call("scene.add", params as unknown as Record<string, unknown>) as Promise<SceneView>;
  }

  /** Fill a graphic that is on a scene, by field name, and optionally play it on or take it off. Answers with the records and, if asked, a still. */
  sceneApplyGraphic(params: ApplyGraphicRequest): Promise<Record<string, unknown>> {
    return this._call("scene.apply_graphic", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Apply a layout, making a scene or reshaping one that exists. Applying onto an existing scene keeps the item ids, so the change is a ramp and not a cut. */
  sceneApplyLayout(params: ApplyLayoutRequest): Promise<Record<string, unknown>> {
    return this._call("scene.apply_layout", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** A scene from a set of sources, laid out by the built in layout for that count (full, two-box, three-box, quad, then a grid) or by a named one. Pictures from the media library become sources, and a keyed layout such as virtual-set guesses its key colour from the camera. */
  sceneCreateFrom(params: CreateFromRequest): Promise<CreateFromAnswer> {
    return this._call("scene.create_from", params as unknown as Record<string, unknown>) as Promise<CreateFromAnswer>;
  }

  /** A copy of a scene with new ids throughout, so editing the copy cannot touch the original. */
  sceneDuplicate(params: DuplicateSceneRequest): Promise<SceneView> {
    return this._call("scene.duplicate", params as unknown as Record<string, unknown>) as Promise<SceneView>;
  }

  /** Write a draft back into the live document. Refused, with what changed and who changed it, when somebody changed the scene after the draft was taken; force: true applies it anyway. */
  sceneEditApply(params: ApplyDraftRequest): Promise<Record<string, unknown>> {
    return this._call("scene.edit.apply", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Take a working copy of a scene. Editing is off air by default: the draft is written back on the next take of that scene, or when you apply it. */
  sceneEditBegin(params: EditBeginRequest): Promise<DraftRecord> {
    return this._call("scene.edit.begin", params as unknown as Record<string, unknown>) as Promise<DraftRecord>;
  }

  /** Throw a draft away. The live document is untouched. */
  sceneEditDiscard(params: DraftRequest): Promise<Record<string, unknown>> {
    return this._call("scene.edit.discard", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** The whole collection: as JSON, or as a zip bundle carrying its assets with a hash each, which is what you send somebody. */
  sceneExport(params: ExportRequest2 = {}): Promise<Record<string, unknown>> {
    return this._call("scene.export", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** One scene: its records and where every item actually lands on the canvas. */
  sceneGet(params: SceneRequest): Promise<SceneView> {
    return this._call("scene.get", params as unknown as Record<string, unknown>) as Promise<SceneView>;
  }

  /** Every graphic template this core can place, with what each one takes. */
  sceneGraphicList(): Promise<GraphicListing> {
    return this._call("scene.graphic.list", {}) as Promise<GraphicListing>;
  }

  /** Group the changes that follow into one undo step, until the next mark. This is what makes a drag of forty moves one Ctrl+Z. */
  sceneHistoryMark(params: MarkRequest2 = {}): Promise<Record<string, unknown>> {
    return this._call("scene.history.mark", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Read a collection bundle, a zip or the directory it unpacks to, and add its scenes to this one. Answers with a relink report for any asset that did not come across. */
  sceneImport(params: ImportRequest2): Promise<ImportedReport> {
    return this._call("scene.import", params as unknown as Record<string, unknown>) as Promise<ImportedReport>;
  }

  /** Read an OBS Studio scene collection and add its scenes to this one. Send the file's text as `content` (what a page's file picker reads) or a `path` on the mixer's machine. With `add_sources: true` the sources the scenes draw are added through source.add, and the answer says which were added and why any were not. */
  sceneImportObs(params: ImportObsRequest = {}): Promise<ImportReport> {
    return this._call("scene.import.obs", params as unknown as Record<string, unknown>) as Promise<ImportReport>;
  }

  /** Put something on a scene's canvas. With no transform it lands in the next free cell, so a drop never needs a dialog. */
  sceneItemAdd(params: AddItemRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.add", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Line items up on an edge: left, right, top, bottom, center-x or center-y. */
  sceneItemAlign(params: ItemsRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.align", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Lay items out in a grid of `cols` columns. */
  sceneItemArrangeGrid(params: ItemsRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.arrange_grid", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Bind a geometry property to an expression over the collection's parameters, so changing a number moves everything that follows it. */
  sceneItemBind(params: BindRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.bind", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Copy an item into another scene. The copy keeps the transform and the filters and gets a new id. */
  sceneItemCopy(params: MoveItemRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.copy", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Put items over the whole canvas, filling it and letting the overflow go. */
  sceneItemCoverCanvas(params: ItemsRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.cover_canvas", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Space items evenly between the two on the ends, horizontally or vertically. */
  sceneItemDistribute(params: ItemsRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.distribute", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Hang a filter on one item, so a camera keyed in one scene is not keyed in all of them. */
  sceneItemFilterAdd(params: AddItemFilterRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.filter.add", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Take a filter off an item. */
  sceneItemFilterRemove(params: ItemFilterRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.filter.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Change one of an item's filters, or turn it off without taking it out. */
  sceneItemFilterSet(params: ItemFilterRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.filter.set", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Put items over the whole canvas, keeping their aspect ratio inside it. */
  sceneItemFitToCanvas(params: ItemsRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.fit_to_canvas", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Put items into a group. The picture does not change. */
  sceneItemGroup(params: ItemsRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.group", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Make items the same size as another one. */
  sceneItemMatchSize(params: ItemsRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.match_size", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Move an item to another scene, keeping its transform and filters. */
  sceneItemMove(params: MoveItemRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.move", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Take an item off a scene. */
  sceneItemRemove(params: ItemRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Move an item up or down the stack, between two named neighbours. */
  sceneItemReorder(params: ReorderRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.reorder", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** What one item type takes: a graphic's OGraf schema, or a source or filter plugin's settings schema. The same JSON Schema every client renders an inspector from. */
  sceneItemSchema(params: ItemSchemaRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.schema", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Assign an item's properties. Only the keys named move; the rest are left alone, so calling it twice with the same body changes nothing the second time. */
  sceneItemSet(params: SetItemRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.set", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Take a group apart, leaving every child exactly where it looked. */
  sceneItemUngroup(params: ItemRequest): Promise<Record<string, unknown>> {
    return this._call("scene.item.ungroup", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Read one scene's geometry, to paste onto another. */
  sceneLayoutCopy(params: SceneRequest): Promise<Layout> {
    return this._call("scene.layout.copy", params as unknown as Record<string, unknown>) as Promise<Layout>;
  }

  /** The layouts that ship with the core, with the parameters each one takes. */
  sceneLayoutList(): Promise<LayoutListing> {
    return this._call("scene.layout.list", {}) as Promise<LayoutListing>;
  }

  /** Put one scene's geometry onto another's items, matched by name first and slot order second. Items that match nothing are left alone. */
  sceneLayoutPaste(params: LayoutClipboardRequest): Promise<Record<string, unknown>> {
    return this._call("scene.layout.paste", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Every scene in the collection, with how many items it has, the sources it draws and whether it is armed. */
  sceneList(): Promise<SceneListing> {
    return this._call("scene.list", {}) as Promise<SceneListing>;
  }

  /** The collection's typed parameters, readable without their values, so a client discovers what is fillable before filling it. */
  sceneParamsGet(): Promise<Record<string, unknown>> {
    return this._call("scene.params.get", {}) as Promise<Record<string, unknown>>;
  }

  /** Set the collection's parameter values, declaring any that are new. A `{{name}}` in any string property of any item follows them, so one call changes every lower third that uses it. */
  sceneParamsSet(params: ParamsRequest = {}): Promise<Record<string, unknown>> {
    return this._call("scene.params.set", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** A still of the armed scene as base64 JPEG, the floor every client has. */
  scenePreviewFrame(params: PreviewFrameRequest = {}): Promise<Record<string, unknown>> {
    return this._call("scene.preview.frame", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Arm a scene. The armed scene is the preview, and program.take with no argument takes it. after_take sets what is armed after a take, for every client. */
  scenePreviewSet(params: PreviewRequest = {}): Promise<Record<string, unknown>> {
    return this._call("scene.preview.set", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Put back what your undo took away. */
  sceneRedo(params: HistoryRequest2 = {}): Promise<HistoryStep> {
    return this._call("scene.redo", params as unknown as Record<string, unknown>) as Promise<HistoryStep>;
  }

  /** Delete a scene. What is on air is not touched. */
  sceneRemove(params: SceneRequest): Promise<SceneRemoved> {
    return this._call("scene.remove", params as unknown as Record<string, unknown>) as Promise<SceneRemoved>;
  }

  /** Change a scene's name, its colour, or both. Names and colours live on the document, so every client, the tally and an agent see the same ones. */
  sceneRename(params: RenameSceneRequest): Promise<SceneView> {
    return this._call("scene.rename", params as unknown as Record<string, unknown>) as Promise<SceneView>;
  }

  /** Throw your batch away. What you changed in it goes back to where it was, except where somebody else has changed it since. */
  sceneTransactionAbort(): Promise<Record<string, unknown>> {
    return this._call("scene.transaction.abort", {}) as Promise<Record<string, unknown>>;
  }

  /** Start a batch. Everything you do until the commit applies on one frame or not at all, and undoes in one step. Other clients' edits go on meanwhile. */
  sceneTransactionBegin(): Promise<Record<string, unknown>> {
    return this._call("scene.transaction.begin", {}) as Promise<Record<string, unknown>>;
  }

  /** Apply the batch. */
  sceneTransactionCommit(): Promise<Record<string, unknown>> {
    return this._call("scene.transaction.commit", {}) as Promise<Record<string, unknown>>;
  }

  /** Undo your last change. Each client has its own stack, so this never takes back somebody else's. A drag marked with scene.history.mark undoes as one step. */
  sceneUndo(params: HistoryRequest2 = {}): Promise<HistoryStep> {
    return this._call("scene.undo", params as unknown as Record<string, unknown>) as Promise<HistoryStep>;
  }

  /** Overlaps, items off the canvas, safe area breaches and missing sources: what to fix before saying a scene is done. */
  sceneValidate(params: ValidateRequest = {}): Promise<Validation> {
    return this._call("scene.validate", params as unknown as Record<string, unknown>) as Promise<Validation>;
  }

  /** Where one piece stands, without starting anything. */
  setupGet(params: SetupRequest2): Promise<SetupStatus> {
    return this._call("setup.get", params as unknown as Record<string, unknown>) as Promise<SetupStatus>;
  }

  /** Where each piece the mixer sets up on first use stands: the browser renderer (`web`) and every first party plugin this copy carries. */
  setupList(): Promise<SetupStatus[]> {
    return this._call("setup.list", {}) as Promise<SetupStatus[]>;
  }

  /** Set a piece up now, or join the set up already running, and answer at once with where it stands. Progress follows as `event/setup.changed`. Sources waiting on the piece start by themselves when it is ready. */
  setupStart(params: SetupRequest2): Promise<SetupStatus> {
    return this._call("setup.start", params as unknown as Record<string, unknown>) as Promise<SetupStatus>;
  }

  /** Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file. */
  sfxImport(params: SfxImportRequest): Promise<SfxPadReply> {
    return this._call("sfx.import", params as unknown as Record<string, unknown>) as Promise<SfxPadReply>;
  }

  /** Every sound pad, with its label, gain, bus and key, and the plays sounding now. */
  sfxList(): Promise<SfxList> {
    return this._call("sfx.list", {}) as Promise<SfxList>;
  }

  /** Fire a pad once into the programme mix, or its bus. Several can sound at once. */
  sfxPlay(params: SfxPlayRequest): Promise<SfxPlaying> {
    return this._call("sfx.play", params as unknown as Record<string, unknown>) as Promise<SfxPlaying>;
  }

  /** Delete a pad and its file, stopping any play of it first. */
  sfxRemove(params: SfxNameRequest): Promise<SfxPadReply> {
    return this._call("sfx.remove", params as unknown as Record<string, unknown>) as Promise<SfxPadReply>;
  }

  /** Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it. */
  sfxSet(params: SfxSetRequest): Promise<SfxPadReply> {
    return this._call("sfx.set", params as unknown as Record<string, unknown>) as Promise<SfxPadReply>;
  }

  /** Stop one play by id, every play of a pad by name, or with neither every pad sounding. */
  sfxStop(params: SfxStopRequest = {}): Promise<SfxStopped> {
    return this._call("sfx.stop", params as unknown as Record<string, unknown>) as Promise<SfxStopped>;
  }

  /** Make another show and start it: empty, a copy of a show (without its outputs, so nothing goes out twice), or from a project file. */
  showAdd(params: ShowAddRequest): Promise<Show> {
    return this._call("show.add", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** Make many shows in one call, such as every channel of a headend. The whole batch is checked first. With dry_run (the default) nothing is made: the answer says what would be, what its renditions would cost and whether the governor would admit them. Without it, every show that fits is made and the rest are refused with why; a show is made whole or not at all. */
  showAddMany(params: ShowAddManyRequest): Promise<ShowAddManyResult> {
    return this._call("show.add_many", params as unknown as Record<string, unknown>) as Promise<ShowAddManyResult>;
  }

  /** Close a show from the page's tab row, as quitting closes the app: nothing of it is deleted. It stops, and stays stopped across a restart of the station, unless keep_running, when it carries on in the background. Refused for the last open show. show.open brings it back. */
  showClose(params: ShowCloseRequest): Promise<Show> {
    return this._call("show.close", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** Every show on this machine: its name, whether it is running, what is on air, what its outputs send and what its process costs. `current` is the show a client reaches when it names none. */
  showList(): Promise<ShowList> {
    return this._call("show.list", {}) as Promise<ShowList>;
  }

  /** Put a closed show back in the tab row. One that closing stopped starts again. */
  showOpen(params: IdRequest): Promise<Show> {
    return this._call("show.open", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** Send a show without compositing to another place: an address (SRT, RTMP, UDP, RTP or RIST), a platform and its key, or hls://<name> to serve it as HLS from this port. Left without a rendition it copies the input's bytes; with one it is planned and admitted by the governor. The key is write only. */
  showOutputAdd(params: ShowOutputAddRequest): Promise<Show> {
    return this._call("show.output.add", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** Stop one output of a show without compositing and forget it, key and all. */
  showOutputRemove(params: ShowOutputRemoveRequest): Promise<Show> {
    return this._call("show.output.remove", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** Change one output of a show without compositing, naming only what moves: another address, a new key, on or off, copy or a rendition. */
  showOutputSet(params: ShowOutputSetRequest): Promise<Show> {
    return this._call("show.output.set", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** Stop a show and remove it with its folder. Refused for the last show and for main, the show the station was started with. */
  showRemove(params: IdRequest): Promise<ShowRemoved> {
    return this._call("show.remove", params as unknown as Record<string, unknown>) as Promise<ShowRemoved>;
  }

  /** Stop and remove many shows. Each id that cannot go (main, or one not there) is refused with why, and the rest go. */
  showRemoveMany(params: ShowRemoveManyRequest): Promise<ShowRemoveManyResult> {
    return this._call("show.remove_many", params as unknown as Record<string, unknown>) as Promise<ShowRemoveManyResult>;
  }

  /** Give a show another name. Its id stays. */
  showRename(params: ShowRenameRequest): Promise<Show> {
    return this._call("show.rename", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** Change a show's name, its input, or whether it composites. Turning compositing on starts a show process whose one source is the input and moves the outputs to it; turning it off hands them back to the direct host, when the show has one source and no scenes in use. A switch can take half a minute, so it answers at once with a task_id and the show as it is; task.get with that id carries this answer, with how long the outputs were off, once it is done. */
  showSet(params: ShowSetRequest): Promise<ShowSetResult> {
    return this._call("show.set", params as unknown as Record<string, unknown>) as Promise<ShowSetResult>;
  }

  /** Start a stopped or failed show. */
  showStart(params: IdRequest): Promise<Show> {
    return this._call("show.start", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** Health, input numbers and each output's numbers for many shows in one read, from what the station already holds, so it is cheap to call every second for two hundred shows. `fields` narrows it to health, input or outputs. */
  showStats(params: ShowStatsRequest = {}): Promise<ShowStatsList> {
    return this._call("show.stats", params as unknown as Record<string, unknown>) as Promise<ShowStatsList>;
  }

  /** Stop a show. It keeps its config, and stays stopped when the station starts again, until show.start. */
  showStop(params: IdRequest): Promise<Show> {
    return this._call("show.stop", params as unknown as Record<string, unknown>) as Promise<Show>;
  }

  /** One JPEG: the whole contact sheet, the programme, or one source cut out of the mosaic. */
  snapshotGet(params: SnapshotRequest): Promise<Record<string, unknown>> {
    return this._call("snapshot.get", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Add a source while the mixer runs. Answers with the id it got and the whole source record. */
  sourceAdd(params: AddSourceRequest): Promise<SourceStatus> {
    return this._call("source.add", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Move a source's audio: the fader, the mute, and for a superimposed page the balance between its own sound and the videos under it. */
  sourceAudioSet(params: AudioSetParams): Promise<SourceAudioState> {
    return this._call("source.audio.set", params as unknown as Record<string, unknown>) as Promise<SourceAudioState>;
  }

  /** Go back from the backup to the source now, over the rule's transition. Refused while the source has no picture. */
  sourceBackupReturn(params: BackupRequest): Promise<SourceStatus> {
    return this._call("source.backup.return", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Keep the backup on even once the source is back, until source.backup.return. */
  sourceBackupStay(params: BackupRequest): Promise<SourceStatus> {
    return this._call("source.backup.stay", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Add another source like one the mixer has: the same address and settings under a new id. A client cannot do this with source.add, because the address it is shown has everything after the host cut off. */
  sourceDuplicate(params: DuplicateSourceRequest): Promise<SourceStatus> {
    return this._call("source.duplicate", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** One source. Refused with the ids that exist when there is no such source. */
  sourceGet(params: IdRequest): Promise<SourceStatus> {
    return this._call("source.get", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Put sources in a tray folder. A tag for finding things, not a group on the canvas. */
  sourceGroup(params: GroupSourcesRequest): Promise<Record<string, unknown>> {
    return this._call("source.group", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** The colour to key a source on: the colour at a point of its picture, or with no point the green or blue screen it stands in front of. */
  sourceKeyColor(params: KeyColorRequest): Promise<KeyColor> {
    return this._call("source.key_color", params as unknown as Record<string, unknown>) as Promise<KeyColor>;
  }

  /** Every source, with its state, whether it has video and audio, and its fader. */
  sourceList(): Promise<SourceStatus[]> {
    return this._call("source.list", {}) as Promise<SourceStatus[]>;
  }

  /** Sources that are not running, and why: failed, could not be started (with the error and the action that fixes it), removed, or unknown. Pass the ids a scene draws, or none for every one the mixer knows about. */
  sourceMissing(params: MissingRequest = {}): Promise<MissingSource[]> {
    return this._call("source.missing", params as unknown as Record<string, unknown>) as Promise<MissingSource[]>;
  }

  /** Take a source's backup away. If the backup is on now, the source is drawn as itself again at once. */
  sourceOnLossClear(params: IdRequest): Promise<SourceStatus> {
    return this._call("source.on_loss.clear", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Give a source a backup: another source drawn in its place, wherever it appears, once it has had no picture for after_secs, and taken off again when it is back. Only the fields named change; a source with no backup yet needs `backup`. */
  sourceOnLossSet(params: SetOnLossRequest): Promise<SourceStatus> {
    return this._call("source.on_loss.set", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Click, scroll and type into a web page source, as a person would in a browser. Points are shares of the page from 0.0 to 1.0. Nothing waits on the page: events the renderer cannot keep up with are dropped and counted. */
  sourcePageInput(params: PageInputRequest): Promise<PageInputResult> {
    return this._call("source.page.input", params as unknown as Record<string, unknown>) as Promise<PageInputResult>;
  }

  /** Take a web page source to another address, or back, forward or reload. A new address is kept as the source's own, so a saved project opens it there. */
  sourcePageNavigate(params: PageNavigateRequest): Promise<PageNavigateResult> {
    return this._call("source.page.navigate", params as unknown as Record<string, unknown>) as Promise<PageNavigateResult>;
  }

  /** Remove a source. If it is on programme the mixer cuts to the slate first. */
  sourceRemove(params: IdRequest): Promise<Record<string, unknown>> {
    return this._call("source.remove", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** Build a source's pipeline again now, rather than waiting for its next retry. For a source that could not be started or was removed, use source.restore. */
  sourceRestart(params: IdRequest): Promise<SourceStatus> {
    return this._call("source.restart", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Put back a source that source.remove took away, as it was: same id, address, settings, fader and mute. The mixer remembers the last sixteen it removed, until it restarts. */
  sourceRestore(params: IdRequest): Promise<SourceStatus> {
    return this._call("source.restore", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Move a seekable source to a position. Answers with where it actually landed. */
  sourceSeek(params: SeekParams): Promise<SourcePositionState> {
    return this._call("source.seek", params as unknown as Record<string, unknown>) as Promise<SourcePositionState>;
  }

  /** Change a running source: its name and colour, its params, or where it runs. The name and colour live on the scene document. Moving a source between the core, a sidecar and a node is `place`; the programme keeps its frame rate across the move and the compositor covers the swap. */
  sourceSet(params: SetSourceRequest): Promise<SourceStatus> {
    return this._call("source.set", params as unknown as Record<string, unknown>) as Promise<SourceStatus>;
  }

  /** Ask a piece of long running work to stop. Cooperative: the answer says the request landed, not that the work has stopped yet. */
  taskCancel(params: TaskRequest): Promise<Record<string, unknown>> {
    return this._call("task.cancel", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** How a piece of long running work is getting on, and its answer once it has one. */
  taskGet(params: TaskRequest): Promise<TaskView> {
    return this._call("task.get", params as unknown as Record<string, unknown>) as Promise<TaskView>;
  }

  /** Every background job this core knows about, newest first. */
  taskList(): Promise<TaskView[]> {
    return this._call("task.list", {}) as Promise<TaskView[]>;
  }

  /** Read an SVG or HTML template the way saving or drawing it would, and say what to fix. Writes nothing. */
  templateCheck(params: TemplateCheckRequest = {}): Promise<TemplateChecked> {
    return this._call("template.check", params as unknown as Record<string, unknown>) as Promise<TemplateChecked>;
  }

  /** A running graphic's fields: each one's label, type, default and what it shows now. */
  templateFields(params: TemplateFieldsRequest): Promise<TemplateFields> {
    return this._call("template.fields", params as unknown as Record<string, unknown>) as Promise<TemplateFields>;
  }

  /** One template, with its SVG or HTML as written. */
  templateGet(params: TemplateGetRequest): Promise<TemplateDoc> {
    return this._call("template.get", params as unknown as Record<string, unknown>) as Promise<TemplateDoc>;
  }

  /** The graphic templates: the built in packs and the SVG and HTML templates in the media library, each with its fields. */
  templateList(): Promise<TemplateList> {
    return this._call("template.list", {}) as Promise<TemplateList>;
  }

  /** Check an SVG or HTML template and write it into the media library. */
  templateSave(params: TemplateSaveRequest): Promise<TemplateSaved> {
    return this._call("template.save", params as unknown as Record<string, unknown>) as Promise<TemplateSaved>;
  }

  /** Make a token for one phone or tablet, with the read, operate (the default) or admin scope. The secret is in this answer and nowhere else: the mixer keeps only a digest of it. Open the page at https://<host>:<port>/#token=<token> to sign the device in. */
  tokenCreate(params: TokenCreateRequest = {}): Promise<TokenCreated> {
    return this._call("token.create", params as unknown as Record<string, unknown>) as Promise<TokenCreated>;
  }

  /** Every device token: its id, label, scope and when it was made. Never a secret. */
  tokenList(): Promise<TokenList> {
    return this._call("token.list", {}) as Promise<TokenList>;
  }

  /** Take a device token back. The device's next call is refused, including on a connection it already has open. */
  tokenRevoke(params: TokenRevokeRequest): Promise<TokenRevoked> {
    return this._call("token.revoke", params as unknown as Record<string, unknown>) as Promise<TokenRevoked>;
  }

  /** Call one of a plugin's tools, in MCP's shape. The name is `<plugin>/<tool>`, or the bare tool name when only one plugin has it. */
  toolCall(params: ToolCallRequest): Promise<Record<string, unknown>> {
    return this._call("tool.call", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

  /** The operator's own stylesheet for the web UI, applied after the theme on every page of this install. Empty when there is none. */
  uiStyleGet(): Promise<UiStyle> {
    return this._call("ui.style.get", {}) as Promise<UiStyle>;
  }

  /** Keep a stylesheet for the web UI, applied after the chosen theme on every page of this install: override the theme's custom properties (--accent, --bg and the rest) or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was. */
  uiStyleSet(params: UiStyleSetRequest): Promise<UiStyle> {
    return this._call("ui.style.set", params as unknown as Record<string, unknown>) as Promise<UiStyle>;
  }

  /** Make an account with a username, a role (view, operate or admin) and a password of at least 8 characters. The first account must be an admin, and once one exists the page asks everybody for a username and password instead of a token. */
  userAdd(params: UserAddRequest): Promise<UserChanged> {
    return this._call("user.add", params as unknown as Record<string, unknown>) as Promise<UserChanged>;
  }

  /** Every account: its name, role, whether it is disabled, and how many sessions it has signed in. Never a password. */
  userList(): Promise<UserList> {
    return this._call("user.list", {}) as Promise<UserList>;
  }

  /** Remove an account and end every session it has at once. The last admin cannot be removed while other accounts remain. */
  userRemove(params: UserNameRequest): Promise<UserChanged> {
    return this._call("user.remove", params as unknown as Record<string, unknown>) as Promise<UserChanged>;
  }

  /** Give an account a new password, for somebody who forgot theirs. Every session it has ends, so whoever knew the old password is signed out. */
  userResetPassword(params: UserPasswordRequest): Promise<UserChanged> {
    return this._call("user.reset_password", params as unknown as Record<string, unknown>) as Promise<UserChanged>;
  }

  /** The signed in browsers, everybody's or one account's: when each signed in, from which address and browser, when it expires and when it was last seen. */
  userSessions(params: UserSessionsRequest = {}): Promise<SessionList> {
    return this._call("user.sessions", params as unknown as Record<string, unknown>) as Promise<SessionList>;
  }

  /** End sessions: one by its id, every session of one account by its name, or with neither every session of everybody. Each browser it ends is asked to sign in again on its next call. */
  userSignOut(params: UserSignOutRequest = {}): Promise<SignedOut> {
    return this._call("user.sign_out", params as unknown as Record<string, unknown>) as Promise<SignedOut>;
  }

  /** Change an account's role, confirm policy, or whether it is disabled. Disabling ends every session it has at once. The last admin cannot be disabled or given a lower role. */
  userUpdate(params: UserUpdateRequest): Promise<UserChanged> {
    return this._call("user.update", params as unknown as Record<string, unknown>) as Promise<UserChanged>;
  }

  /** This show's health (its state and alarms, null in the first second) and the thresholds they are judged by. */
  vitalsGet(): Promise<Record<string, unknown>> {
    return this._call("vitals.get", {}) as Promise<Record<string, unknown>>;
  }

  /** Change the alarm thresholds, or whether a mosaic is kept up for the black and freeze checks while nobody is looking. Fields left out keep their defaults; a duration of 0 switches that check off. Applies within a second. */
  vitalsSet(params: VitalsConfig = {}): Promise<Record<string, unknown>> {
    return this._call("vitals.set", params as unknown as Record<string, unknown>) as Promise<Record<string, unknown>>;
  }

}
