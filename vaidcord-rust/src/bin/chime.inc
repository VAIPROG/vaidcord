use vaidcord::{
    Error,
    voice::{OpusFrameSource, opus::Encoder},
};

/// Two notes with a soft attack and release, 20 packets per note.
pub fn chime() -> Result<OpusFrameSource<std::vec::IntoIter<Vec<u8>>>, Error> {
    let mut encoder = Encoder::new()?;
    let mut frames = Vec::new();
    for hz in [523.25, 659.25] {
        for frame in 0..20 {
            let mut pcm = [0; 1920];
            for (index, pair) in pcm.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let t = (frame * 960 + index) as f64 / 48000.;
                let wave = (std::f64::consts::TAU * hz * t).sin();
                let gain = (std::f64::consts::PI * t / 0.4).sin().powi(2);
                pair.fill((4500. * gain * wave) as i16);
            }
            frames.push(encoder.encode(&pcm)?);
        }
    }
    Ok(OpusFrameSource::new(frames.into_iter()))
}
