// 1. Importamos las herramientas
use fantoccini::{ClientBuilder, Locator}; // Asegúrate de que Locator esté aquí
use scraper::{Html, Selector};
use serde::Serialize;
use serde_json::{self, to_string};
use std::fs::File;
use std::io::Write;
use std::vec;
use tokio;

#[derive(Serialize)]
struct Match {
    teams: Vec<String>,
    achievements: Achievement,
}
#[derive(Serialize)]
struct Achievement {
    local_win: String,
    draw: String,
    away_win: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 2. Conectarse al WebDriver
    let caps = serde_json::from_str(r#"{"browserName":"chrome","goog:chromeOptions":{"args":[]}}"#)
        .unwrap();
    let c = ClientBuilder::native()
        .capabilities(caps)
        .connect("http://localhost:64673")
        .await?;

    // 3. Navegar a la página dinámica
    c.goto("https://ven.1xbet.com/es").await?;

    // CAMBIO CLAVE: Espera a que el elemento dinámico aparezca usando un Locator
    let wait_locator =
        Locator::Css("span.ui-caption--size-s.ui-caption.express-day-item-header__title");
    c.wait().for_element(wait_locator).await?;

    // 4. Obtener el código HTML de la página (¡después del JS!)
    let html = c.source().await?;
    let document = Html::parse_document(&html);

    // 5. Usa un Selector de scraper para analizar el HTML
    let card_selector =
        Selector::parse("li.dashboard-game--theme-gray-100.dashboard-game.dashboard-champ__game")
            .unwrap();
    let div_selector = Selector::parse("span.ui-team-scores__teams.ui-team-scores-teams").unwrap();
    let match_selector =
        Selector::parse("span.ui-caption--size-m.ui-caption.dashboard-game-team-info__name")
            .unwrap();
    let achievement_group_selector =
        Selector::parse("div.dashboard-markets.dashboard-game__group").unwrap();
    let achievement_selector = Selector::parse("span.ui-market__value").unwrap();

    let mut matches: Vec<Match> = Vec::new();

    for card in document.select(&card_selector) {
        let mut game: Vec<String> = Vec::new();
        if let Some(div_element) = card.select(&div_selector).next() {
            for span in div_element.select(&match_selector) {
                let span_text = span.text().collect::<String>();
                game.push(span_text);
            }
        } else {
            println!("No match found!!")
        }
        let mut local_win: String = "".to_string();
        let mut draw: String = "".to_string();
        let mut away_win: String = "".to_string();
        let mut i: u8 = 0;
        if let Some(achievement_group_element) = card.select(&achievement_group_selector).next() {
            for achievement in achievement_group_element.select(&achievement_selector) {
                i += 1;
                let achievement_text = achievement.text().collect::<String>();
                match i {
                    1 => local_win = achievement_text,
                    2 => draw = achievement_text,
                    3 => away_win = achievement_text,
                    _ => (),
                }
            }
        } else {
            println!("No achievements found!!")
        }

        matches.push(Match {
            teams: game,
            achievements: Achievement {
                local_win,
                draw,
                away_win,
            },
        })
    }

    // 1. Convertir el vector de citas a una cadena de texto JSON
    let json_output = serde_json::to_string_pretty(&matches)?;

    // 2. Crear un nuevo archivo y escribir la cadena JSON en él
    let mut file = File::create("matches.json")?;
    file.write_all(json_output.as_bytes())?;

    println!("Datos guardados exitosamente en 'matches.json'");

    c.close().await?;

    Ok(())
}
