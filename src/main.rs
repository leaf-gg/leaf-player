use std::cell::RefCell;
use std::rc::Rc;

slint::include_modules!();

fn main() {
    let ui = match AppWindow::new() {
        Ok(u) => u,
        Err(e) => {
            eprintln!("Error occurred creating UI: {}", e);
            return;
        }
    };

    // aqui guardamos qual música foi escolhida
    let selected_file = Rc::new(RefCell::new(None));

    // botão: abrir arquivo
    {
        let selected_file = selected_file.clone();

        ui.on_open_file(move || {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Audio", &["mp3", "flac"])
                .pick_file()
            {
                println!("Arquivo escolhido: {:?}", path);

                *selected_file.borrow_mut() =
                    Some(path.to_string_lossy().to_string());
            }
        });
    }

    // botão: tocar música
    {
        let selected_file = selected_file.clone();

        ui.on_play(move || {
            if let Some(path) = selected_file.borrow().clone() {
                if let Err(e) = play_music(path) {
                    eprintln!("Error occurred: {}", e);
                }
            } else {
                println!("Escolha uma música primeiro");
            }
        });
    }

    ui.run().unwrap();
}

fn play_music(path: String) -> Result<(), Box<dyn std::error::Error>> {
    use rodio::{Decoder, OutputStream, Sink};
    use std::fs::File;
    use std::io::BufReader;
    let (_stream, handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&handle)?;

    let file = BufReader::new(File::open(path)?);
    let source = Decoder::new(file)?;

    sink.append(source);
    sink.sleep_until_end();
    Ok(())
}