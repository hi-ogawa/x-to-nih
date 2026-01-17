use nih_plug::prelude::*;
use std::sync::Arc;

struct Tremolo {
    params: Arc<TremoloParams>,
}

#[derive(Params)]
struct TremoloParams {
    #[id = "freq"]
    pub freq: FloatParam,

    #[id = "depth"]
    pub depth: FloatParam,

    #[id = "wet_dry"]
    pub wet_dry: FloatParam,
}

impl Default for Tremolo {
    fn default() -> Self {
        Self {
            params: Arc::new(TremoloParams::default()),
        }
    }
}

impl Default for TremoloParams {
    fn default() -> Self {
        Self {
            freq: FloatParam::new("Freq", 5.0, FloatRange::Linear { min: 0.1, max: 50.0 })
                .with_unit(" Hz"),
            depth: FloatParam::new("Depth", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),
            wet_dry: FloatParam::new("Wet/Dry", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
        }
    }
}

impl Plugin for Tremolo {
    const NAME: &'static str = "x-to-nih Tremolo";
    const VENDOR: &'static str = "x-to-nih";
    const URL: &'static str = "https://github.com/hi-ogawa/x-to-nih";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        aux_input_ports: &[],
        aux_output_ports: &[],
        names: PortNames::const_default(),
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // TODO: Replace with actual Faust DSP
        // For now, just pass through
        for channel_samples in buffer.iter_samples() {
            let _freq = self.params.freq.smoothed.next();
            let _depth = self.params.depth.smoothed.next();
            let wet = self.params.wet_dry.smoothed.next();

            for sample in channel_samples {
                // Placeholder: just apply wet/dry mix (dry = unchanged)
                *sample *= wet;
            }
        }

        ProcessStatus::Normal
    }
}

impl ClapPlugin for Tremolo {
    const CLAP_ID: &'static str = "com.x-to-nih.tremolo";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Vactrol tremolo effect");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Modulation,
    ];
}

impl Vst3Plugin for Tremolo {
    const VST3_CLASS_ID: [u8; 16] = *b"xtonihTremoloFX";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Modulation];
}

nih_export_clap!(Tremolo);
nih_export_vst3!(Tremolo);
