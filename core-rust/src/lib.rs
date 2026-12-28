//! Núcleo compartilhado do nullScreen.
//!
//! A captura de tela e a codificação são responsabilidade de cada
//! plataforma. Este crate concentra regras reaproveitáveis, como estado
//! da gravação, presets e o futuro replay buffer.

/// Estado básico de uma sessão de gravação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingState {
    Idle,
    Recording,
    Paused,
}

/// Presets iniciais de qualidade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityPreset {
    Hd720p30,
    Hd720p60,
    FullHd1080p30,
    FullHd1080p60,
}
