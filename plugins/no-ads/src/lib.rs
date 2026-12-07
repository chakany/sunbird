//! Hides Nitro upsells, the Shop, Orbs, Quests and similar promotions. The
//! host matches each pattern against accessibility ids as views appear, so a
//! hide also reaches screens the plugin has not seen yet.

use std::cell::RefCell;

use sunbird::plugin::{
   log::{
      Level,
      write,
   },
   tweaks::{
      Held,
      hide,
   },
};

/// Nitro banners, locked-feature prompts and upgrade cards.
const NITRO: &[&str] = &["dm-nitro-row"];
/// The Shop tab, Orbs balances and Orbs offers.
const SHOP: &[&str] = &["dm-shop-row", "dm-shop-row-item"];
/// Quests, event ads and promotion cards.
const PROMOTIONS: &[&str] = &["dm-quests"];
/// The Nitro Gift button in the message box.
const GIFT: &[&str] = &["composer.gift"];

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "nitro",
      title = "Hide Nitro upsells",
      description = "Remove Nitro banners, premium prompts and upgrade cards",
      default = true
   )]
   nitro: bool,
   #[setting(
      key = "shop",
      title = "Hide the Shop and Orbs",
      description = "Remove Shop entries, Orbs balances and Orbs offers",
      default = true
   )]
   shop: bool,
   #[setting(
      key = "promotions",
      title = "Hide Quests and promotions",
      description = "Remove Quests, event ads and promotion cards",
      default = true
   )]
   promotions: bool,
   #[setting(
      key = "gift",
      title = "Hide the Gift button",
      description = "Remove the Nitro Gift button from the message box",
      default = true
   )]
   gift: bool,
   #[setting(
      key = "extra",
      title = "Extra ids",
      description = "Exact view ids to hide, one per line",
      default = ""
   )]
   extra: String,
}

thread_local! {
   static HELD: RefCell<Vec<Held>> = const { RefCell::new(Vec::new()) };
}

fn hold_ids(ids: &[&str]) {
   for id in ids {
      match hide(id) {
         Ok(held) => HELD.with_borrow_mut(|helds| helds.push(held)),
         Err(err) => write(Level::Info, &format!("no-ads: {id}: {}", err.name())),
      }
   }
}

fn sync(options: &Options) {
   HELD.with_borrow_mut(|held| held.clear());
   if options.nitro {
      hold_ids(NITRO);
   }
   if options.shop {
      hold_ids(SHOP);
   }
   if options.promotions {
      hold_ids(PROMOTIONS);
   }
   if options.gift {
      hold_ids(GIFT);
   }
   let extra: Vec<&str> = options
      .extra
      .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
      .filter(|id| !id.is_empty())
      .collect();
   hold_ids(&extra);
}

struct NoAds;

#[sunbird_sdk::plugin(
   settings: Options,
   grants: [],
   description: "Hides Nitro upsells, the Shop, Orbs, Quests and similar promotions",
   version: "0.1.0",
   author: "jch",
)]
impl Plugin for NoAds {
   async fn init() -> Result<(), String> {
      sync(&Options::load());
      Ok(())
   }

   async fn setting_changed(_key: OptionsKey, options: Options) {
      sync(&options);
   }
}
