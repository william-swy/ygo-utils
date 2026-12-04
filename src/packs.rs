use std::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct CardInfo {
    pub name: String,
    pub rarity: Rarity,
    pub pack_name: String,
    // temp removing to simply logic. 
    // Some cards will be marked as forbidden, making it harder to determine removed_on date.
    // pub removed_on: Option<chrono::NaiveDate>, 
    // pub added_on: Option<chrono::NaiveDate>,
}

#[derive(Debug, PartialEq, Default, Serialize, Deserialize)]
pub enum Rarity {
    UR,
    SR,
    R,
    #[default]
    N,
}

#[derive(Debug)]
pub struct Pack {
    pub name: String,
    url: url::Url,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PackContents {
    pub cards: Vec<CardInfo>,
}

#[derive(Default)]
pub struct CardInfoBuilder {
    name: String,
    rarity: Rarity,
    pack_name: String,
    // removed_on: Option<chrono::NaiveDate>,
    // added_on: Option<chrono::NaiveDate>,
}

pub async fn get_all_secret_packs() -> Result<Vec<Pack>, PackError> {
    let initial_url =
        url::Url::parse("https://yugipedia.com/wiki/Category:Yu-Gi-Oh!_Master_Duel_Secret_Packs")?;

    let a_href_selector = scraper::Selector::parse("a[href]")?;

    let pack_name_selector = scraper::Selector::parse("div#mw-pages li")?;

    let client = reqwest::Client::builder().user_agent("ygo-utils").build()?;

    let mut packs = Vec::new();

    let mut next_page = Some(initial_url.clone());

    while let Some(url) = next_page {
        let content = client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        let doc = scraper::Html::parse_document(&content);

        for item in doc.select(&pack_name_selector) {
            if let Some(e) = item.select(&a_href_selector).next() {
                let name = e.text().collect::<String>();

                let name = name.trim_suffix("(set)").trim().to_owned();

                // Should exist since the select is already searching for <a> that contain href
                let rel_url = e.value().attr("href").expect("expected href to exist");

                packs.push(Pack {
                    name,
                    url: initial_url.join(rel_url)?,
                });
            }
        }

        next_page = get_next_page_rel_url(&a_href_selector, &doc)
            .map(|url| initial_url.join(url))
            .and_then(Result::ok);
    }

    Ok(packs)
}

fn get_next_page_rel_url<'a>(
    selector: &scraper::Selector,
    content: &'a scraper::Html,
) -> Option<&'a str> {
    content
        .select(selector)
        .filter(|e| {
            let text = e.text().collect::<String>();
            text.contains("next page")
        })
        .next()
        .map(|e| e.value().attr("href"))
        .flatten()
}

pub async fn get_pack_contents(pack: &Pack) -> Result<PackContents, PackError> {
    let client = reqwest::Client::builder().user_agent("ygo-utils").build()?;

    let content = client
        .get(pack.url.clone())
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;

    let mut contents = Vec::<CardInfo>::new();

    let set_list_selector = scraper::Selector::parse("div.set-list table.card-list")?;

    let table_row_selector = scraper::Selector::parse("tbody tr")?;
    let th_selector = scraper::Selector::parse("th")?;
    let td_selector = scraper::Selector::parse("td")?;
    let a_selector = scraper::Selector::parse("a")?;

    let doc = scraper::Html::parse_document(&content);

    let mut set_lists = doc.select(&set_list_selector);

    let card_set_rows = set_lists
        .next()
        .ok_or(PackError {
            message: "Failed to find card list".to_owned(),
        })?
        .select(&table_row_selector);

    for row in card_set_rows {
        if row.select(&th_selector).next().is_some() {
            continue;
        }

        let (name, rarity, _added_on, _removed_on) =
            extract_card_info_from_row(row, &td_selector, &a_selector)?;
        contents.push(CardInfo {
            name,
            rarity,
            pack_name: pack.name.clone(),
            // removed_on,
            // added_on,
        });
    }

    // // Assume second table is always the cards removed
    // if let Some(removed_list_rows) = set_lists.next().map(|e| e.select(&table_row_selector)) {
    //     for row in removed_list_rows {
    //         if row.select(&th_selector).next().is_some() {
    //             continue;
    //         }

    //         let (name, rarity, added_on, removed_on) =
    //             extract_card_info_from_row(row, &td_selector, &a_selector)?;
    //         if removed_on.is_none() {
    //             return Err(PackError {
    //                 message: format!("{} is marked as removed with no removal date from pack {}", name, pack.name),
    //             });
    //         }
    //         contents.push(CardInfo {
    //             name,
    //             rarity,
    //             pack_name: pack.name.clone(),
    //             removed_on,
    //             added_on,
    //         });
    //     }
    // }

    Ok(PackContents { cards: contents })
}

// fn extract_added_date(content: &str) -> Option<Result<chrono::NaiveDate, PackError>> {
//     for segment in content.split('.') {
//         if segment.starts_with("Added on") {
//             return Some(
//                 chrono::NaiveDate::parse_from_str(
//                     segment.trim_prefix("Added on").trim(),
//                     "%B %d, %Y",
//                 )
//                 .map_err(|_| PackError {
//                     message: format!("Failed to parse added date from: {}", content),
//                 }),
//             );
//         }
//     }
//     None
// }

// fn extract_removed_date(content: &str) -> Option<Result<chrono::NaiveDate, PackError>> {
//     for segment in content.split('.') {
//         if segment.starts_with("Removed on") {
//             return Some(
//                 chrono::NaiveDate::parse_from_str(
//                     segment.trim_prefix("Removed on").trim(),
//                     "%B %d, %Y",
//                 )
//                 .map_err(|_| PackError {
//                     message: format!("Failed to parse removed date from: {}", content),
//                 }),
//             );
//         }
//     }
//     None
// }

fn extract_card_info_from_row(
    row: scraper::ElementRef,
    td_sel: &scraper::Selector,
    a_sel: &scraper::Selector,
) -> Result<
    (
        String,
        Rarity,
        Option<chrono::NaiveDate>,
        Option<chrono::NaiveDate>,
    ),
    PackError,
> {
    let mut cells = row.select(td_sel);

    let name_cell_content = cells
        .next()
        .map(|e| get_first_text_in_first_a(e, a_sel))
        .flatten();
    let rarity_cell_content = cells
        .next()
        .map(|e| get_first_text_in_first_a(e, a_sel))
        .flatten();

    let _type_cell = cells.next(); // currently not parsed

    // let notes_cell = cells.next().map(|e| e.text().next()).flatten();

    if let [Some(name), Some(rarity_str)] = [name_cell_content, rarity_cell_content] {
        let rarity = Rarity::from_str(rarity_str)?;

        // if let Some(notes) = notes_cell {
        //     if let Some(added_date) = extract_added_date(notes) {
        //         Ok((
        //             name.to_owned(),
        //             rarity,
        //             Some(added_date.map_err(|e| PackError {
        //                 message: format!("{} - Pack: {}", e.message, name),
        //             })?),
        //             None,
        //         ))
        //     } else {
        //         if let Some(removed_date) = extract_removed_date(notes) {
        //             Ok((
        //                 name.to_owned(),
        //                 rarity,
        //                 None,
        //                 Some(removed_date.map_err(|e| PackError {
        //                     message: format!("{} - Pack: {}", e.message, name),
        //                 })?),
        //             ))
        //         } else {
        //             Ok((name.to_owned(), rarity, None, None))
        //         }
        //     }
        // } else {
        //     Ok((name.to_owned(), rarity, None, None))
        // }
        Ok((name.to_owned(), rarity, None, None))
    } else {
        Err(PackError {
            message: "Could not extract card name or rarity".to_owned(),
        })
    }
}

// Looks for a <a> in the provided element. Gets the first text in the found <a>
fn get_first_text_in_first_a<'a>(
    e: scraper::ElementRef<'a>,
    a_sel: &scraper::Selector,
) -> Option<&'a str> {
    e.select(a_sel).next().map(|a| a.text().next()).flatten()
}

#[derive(Debug)]
pub struct PackError {
    message: String,
}

impl std::fmt::Display for PackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for PackError {}

// Adjust this later
impl From<reqwest::Error> for PackError {
    fn from(value: reqwest::Error) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

impl From<url::ParseError> for PackError {
    fn from(value: url::ParseError) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

impl From<scraper::error::SelectorErrorKind> for PackError {
    fn from(value: scraper::error::SelectorErrorKind) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

impl std::str::FromStr for Rarity {
    type Err = PackError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "ultra rare" => Ok(Rarity::UR),
            "super rare" => Ok(Rarity::SR),
            "rare" => Ok(Rarity::R),
            "common" => Ok(Rarity::N),
            _ => Err(PackError {
                message: format!("{} is invalid rarity", s),
            }),
        }
    }
}

impl From<Vec<CardInfo>> for PackContents {
    fn from(value: Vec<CardInfo>) -> Self {
        Self { cards: value }
    }
}

impl CardInfo {
    pub fn builder() -> CardInfoBuilder {
        CardInfoBuilder::default()
    }
}

impl CardInfoBuilder {
    pub fn build(self) -> CardInfo {
        CardInfo {
            name: self.name,
            rarity: self.rarity,
            pack_name: self.pack_name,
            // removed_on: self.removed_on,
            // added_on: self.added_on,
        }
    }

    pub fn name<V>(mut self, value: V) -> Self
    where
        V: Into<String>,
    {
        self.name = value.into();
        self
    }

    pub fn rarity(mut self, value: Rarity) -> Self {
        self.rarity = value;
        self
    }

    pub fn pack_name<V>(mut self, value: V) -> Self
    where
        V: Into<String>,
    {
        self.pack_name = value.into();
        self
    }

    // pub fn removed_on(mut self, value: chrono::NaiveDate) -> Self {
    //     self.removed_on = Some(value);
    //     self
    // }

    // pub fn added_on(mut self, value: chrono::NaiveDate) -> Self {
    //     self.added_on = Some(value);
    //     self
    // }
}
