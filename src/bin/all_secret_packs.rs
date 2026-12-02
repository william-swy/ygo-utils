use ygo_utils::packs;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let res = packs::get_all_secret_packs().await?;
    for pack in res {
        println!("{}", pack.name);
    }
    Ok(())
}