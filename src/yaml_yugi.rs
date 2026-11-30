pub struct Client {
    client: reqwest::Client,
}

pub struct BanListName {
    pub effective_date: chrono::NaiveDate,
}

#[derive(serde::Deserialize, Debug)]
pub struct BanListVector {
    // String is Konami id, i32 is count
    pub regulation: std::collections::HashMap<String, i32>
}

#[derive(Debug)]
pub struct ParseBanListNameErr;

#[derive(serde::Deserialize, Debug)]
struct GithubDirectory {
    name: String,
}

impl Client {
    pub fn new() -> Result<Self, reqwest::Error> {
        Ok(Self { 
            client: reqwest::Client::builder()
                .user_agent("ygo-utils")
                .build()?
        })
    }

    pub async fn get_banlists(&self) -> Result<Vec<BanListName>, reqwest::Error> {
        let res = self.client
            .get("https://api.github.com/repos/DawnbrandBots/yaml-yugi-limit-regulation/contents/data/master-duel")
            .send()
            .await?
            .json::<Vec<GithubDirectory>>()
            .await?;

        Ok(res.iter()
            .filter_map(|dir| 
                Self::banlist_date_file(&dir.name)
                    .map(|date| BanListName {
                        effective_date: date,
                    })
            )
            .collect())
    }

    fn banlist_date_file(name: &str) -> Option<chrono::NaiveDate> {
        if name.ends_with(".name.json") {
            return None
        }

        let prefix = name.split(".").next();

        if let Some(date) = prefix {
            return chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()
        }

        return None
    }

    pub async fn get_banlist_content(&self, ban_list_name: &BanListName) -> Result<BanListVector, reqwest::Error> {
        self.client
            .get(std::format!("https://api.github.com/repos/DawnbrandBots/yaml-yugi-limit-regulation/contents/data/master-duel/{}.vector.json", ban_list_name.effective_date))
            .header(
                reqwest::header::ACCEPT, 
                "application/vnd.github.raw+json"
            )
            .send()
            .await?
            .json::<BanListVector>()
            .await
    }
}

// impl BanListName {
//     pub fn as_str(&self) -> &str {
//         &self.effective_date.
//     }
// }

impl std::fmt::Display for BanListName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::write!(f, "{}", self.effective_date)
    }
}

impl std::str::FromStr for BanListName {
    type Err = ParseBanListNameErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .map(|date| Self {
                effective_date: date
            })?)
    }
}

impl std::error::Error for ParseBanListNameErr {}

impl std::fmt::Display for ParseBanListNameErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::write!(f, "Invalid ban list name")
    }
}

impl From<chrono::format::ParseError> for ParseBanListNameErr {
    fn from(_value: chrono::format::ParseError) -> Self {
        Self{}
    }
}

