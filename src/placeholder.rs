use reqwest;
use scraper::{Html, Selector};
use serde::Serialize;
use serde_json;
use std::fs::File;
use std::io::Write;

#[derive(Debug, Serialize)] // Agregamos el trait Serialize aquí
struct Quote {
    text: String,
    author: String,
    tags: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut url = "http://quotes.toscrape.com/js/".to_string();
    let next_page_selector = Selector::parse("li.next a").unwrap();
    let mut quotes: Vec<Quote> = Vec::new();

    loop {
        // ... (Tu código para hacer la petición y el bucle para las tarjetas) ...
        println!("Haciendo la petición a: {}", url);
        let body = reqwest::get(&url).await?.text().await?;
        let document = Html::parse_document(&body);

        let card_selector = Selector::parse("div.quote").unwrap();
        let quote_selector = Selector::parse("span.text").unwrap();
        let author_selector = Selector::parse("span small.author").unwrap();
        let tag_selector = Selector::parse("div.tags a").unwrap();

        for card in document.select(&card_selector) {
            let mut text: String = "".to_string();
            let mut author: String = "".to_string();
            let mut tags: Vec<String> = Vec::new();

            if let Some(quote_element) = card.select(&quote_selector).next() {
                let quote_text = quote_element.text().collect::<String>();
                text = quote_text.trim().to_string();
            }

            if let Some(author_element) = card.select(&author_selector).next() {
                let author_text = author_element.text().collect::<String>();
                author = author_text.trim().to_string();
            }

            for tag in card.select(&tag_selector) {
                let tag_text = tag.text().collect::<String>();
                tags.push(tag_text.trim().to_string());
            }

            let complete_quote: Quote = Quote { text, author, tags };
            quotes.push(complete_quote);
        }

        if let Some(next_page_link) = document.select(&next_page_selector).next() {
            let next_page_relative_url = next_page_link.value().attr("href").unwrap();
            url = format!("http://quotes.toscrape.com{}", next_page_relative_url);
        } else {
            println!("No se encontraron más páginas. ¡Scraping terminado!");
            break;
        }
    }

    // --- Aquí está la parte nueva para guardar en JSON ---
    println!("Total de citas encontradas: {}", quotes.len());

    // 1. Convertir el vector de citas a una cadena de texto JSON
    let json_output = serde_json::to_string_pretty(&quotes)?;

    // 2. Crear un nuevo archivo y escribir la cadena JSON en él
    let mut file = File::create("citas.json")?;
    file.write_all(json_output.as_bytes())?;

    println!("Datos guardados exitosamente en 'citas.json'");

    Ok(())
}
