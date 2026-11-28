//! İşçiden arayüze giden olaylar (`indirme` olayı).

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::model::Category;

pub const EVENT: &str = "indirme";
pub const LOGIN_EVENT: &str = "giris";

#[derive(Debug, Clone, Serialize)]
pub struct CatPlan {
    pub key: Category,
    pub toplam: usize,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CatOzet {
    pub key: Option<Category>,
    pub indirildi: usize,
    pub silinmis: usize,
    pub giris_gerekli: usize,
    pub medya_yok: usize,
    pub hata: usize,
    pub atlandi: usize,
    /// "Hataları / giriş isteyenleri yeniden dene" için bekleyen sayısı.
    pub yeniden_denenebilir: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "tur", rename_all = "snake_case")]
pub enum DlEvent {
    Basladi { kategoriler: Vec<CatPlan>, web: bool },
    KategoriBasladi { key: Category },
    PostBasladi { key: Category, post_id: String, baslik: String, sira: usize, toplam: usize },
    Bayt { indirilen: u64, toplam: Option<u64> },
    PostBitti { key: Category, post_id: String, durum: String, dosyalar: Vec<String>, not: String },
    KategoriBitti { key: Category },
    ModDegisti { web: bool, neden: String },
    DogrulamaGerekli { url: String, sayi: u32 },
    DogrulamaCozuldu,
    GirisGerekliIlk,
    Duraklatildi { neden: String },
    DevamEdiyor,
    Bekliyor { saniye: u64, neden: String },
    Bitti { ozet: Vec<CatOzet>, iptal: bool },
    Hata { mesaj: String },
}

pub fn emit(app: &AppHandle, e: DlEvent) {
    let _ = app.emit_to("main", EVENT, e);
}

pub fn emit_login(app: &AppHandle, v: Option<bool>) {
    let _ = app.emit_to("main", LOGIN_EVENT, v);
}
