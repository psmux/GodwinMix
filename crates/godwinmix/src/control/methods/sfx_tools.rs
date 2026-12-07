//! The `sfx.*` method table: what each one is called, who may call it, and
//! the tool description a model reads.

use super::*;

pub fn register(reg: &mut Registry<Call>) {
    reg.register(
        MethodDef::new("sfx.list", Scope::Read, "Every sound pad, with its label, gain, bus and key, and the plays sounding now.", handler(list))
            .result(schema_of::<SfxList>)
            .tool(
                "list_sound_pads",
                Tier::Search,
                "List the sound pads: short sounds an operator fires into the programme (applause, a \
                 sting, a door bell). Each has a `name` to fire it by, a `label`, `gain_db`, and \
                 optionally a `bus` and a `hotkey`. `playing` holds the plays sounding now, by id. \
                 Fire one with play_sound_pad {\"name\": \"applause\"}.",
            ),
    );
    reg.register(
        MethodDef::new("sfx.import", Scope::Operate, "Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file.", handler(import))
            .params(schema_of::<SfxImportRequest>)
            .result(schema_of::<SfxPadReply>)
            .not_idempotent()
            .tool(
                "import_sound_pad",
                Tier::Search,
                "Import a short sound file (wav, mp3, ogg, flac, m4a, up to two minutes) as a pad, by \
                 its path on the mixer's machine or its name in the media library. The file is read \
                 once to check it is sound. Example: import_sound_pad {\"path\": \
                 \"C:/Users/me/Music/applause.wav\", \"label\": \"Applause\", \"gain_db\": -6}. \
                 Then fire it with play_sound_pad {\"name\": \"applause\"}.",
            ),
    );
    reg.register(
        MethodDef::new("sfx.set", Scope::Operate, "Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it.", handler(set))
            .params(schema_of::<SfxSetRequest>)
            .result(schema_of::<SfxPadReply>)
            .tool(
                "set_sound_pad",
                Tier::Search,
                "Change a pad in place. Example: set_sound_pad {\"name\": \"applause\", \"gain_db\": \
                 -3, \"bus\": \"stream-mix\", \"hotkey\": \"F5\"}. \"bus\": \"\" plays it into the \
                 programme again. Plays already sounding keep what they started with.",
            ),
    );
    reg.register(
        MethodDef::new("sfx.remove", Scope::Operate, "Delete a pad and its file, stopping any play of it first.", handler(remove))
            .params(schema_of::<SfxNameRequest>)
            .result(schema_of::<SfxPadReply>)
            .destructive()
            .tool(
                "remove_sound_pad",
                Tier::Search,
                "Delete a sound pad and the copy of its file the mixer keeps. Any play of it stops \
                 first. Example: remove_sound_pad {\"name\": \"applause\"}.",
            ),
    );
    reg.register(
        MethodDef::new("sfx.play", Scope::Operate, "Fire a pad once into the programme mix, or its bus. Several can sound at once.", handler(play))
            .params(schema_of::<SfxPlayRequest>)
            .result(schema_of::<SfxPlaying>)
            .not_idempotent()
            .tool(
                "play_sound_pad",
                Tier::Search,
                "Play a sound pad once, live, into the programme mix (or the pad's bus, or `bus` for \
                 this play). Answers the play's `id`, which stop_sound_pad takes. Example: \
                 play_sound_pad {\"name\": \"applause\"}, or {\"name\": \"sting\", \"gain_db\": -10}.",
            ),
    );
    reg.register(
        MethodDef::new("sfx.stop", Scope::Operate, "Stop one play by id, every play of a pad by name, or with neither every pad sounding.", handler(stop))
            .params(schema_of::<SfxStopRequest>)
            .result(schema_of::<SfxStopped>)
            .tool(
                "stop_sound_pad",
                Tier::Search,
                "Cut plays short. stop_sound_pad {\"id\": \"applause-3\"} stops one, {\"name\": \
                 \"applause\"} every play of that pad, {} every pad sounding. Answers the ids cut.",
            ),
    );
}
