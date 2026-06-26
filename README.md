# 🔢 base64-cli

Base64 encode/decode işlemleri yapan komut satırı aracı. **Algoritma
RFC 4648 spesifikasyonuna göre sıfırdan implemente edilmiştir** —
harici crate (örn. `base64` crate'i) kullanılmaz.

## Özellikler

- 🔄 Encode ve decode, metin/dosya/stdin girdisiyle
- 🌐 URL-safe alfabe desteği (`--url-safe`, `+`/`/` yerine `-`/`_`)
- 🚫 Dolgu karakteri olmadan çıktı (`--no-padding`)
- 📁 Dosyadan okuma/dosyaya yazma (ikili dosyalar dahil)
- 📥 Stdin/pipe desteği
- 🪶 Sıfır harici bağımlılık

## Kurulum

```bash
cargo build --release
# Derlenen ikili dosya: target/release/base64-cli
```

## Kullanım

```bash
# Metin encode/decode
base64-cli encode "merhaba dünya"
base64-cli decode "bWVyaGFiYSBkw7xueWE="

# Dosyadan encode (ikili dosyalar dahil)
base64-cli encode --file resim.png --output resim.b64

# Dosyadan decode
base64-cli decode --file resim.b64 --output resim_geri.png

# Stdin ile
echo "merhaba" | base64-cli encode --stdin

# URL-safe alfabe (URL'lerde kullanılabilir, +/ karakterleri içermez)
base64-cli encode "veri==" --url-safe

# Dolgu karakteri olmadan
base64-cli encode "a" --no-padding
```

| Parametre | Açıklama |
|---|---|
| `--file <yol>` | Dosyadan oku |
| `--stdin` | Stdin'den oku |
| `--output <yol>` | Sonucu dosyaya yaz |
| `--url-safe` | URL-safe alfabe kullan |
| `--no-padding` | `=` dolgu karakteri kullanma (sadece encode) |

## Doğruluk doğrulaması

Bu implementasyon sistemin `base64` komutuyla şu senaryolarda test edilmiş ve **birebir eşleştiği** doğrulanmıştır:

- Tüm padding kombinasyonları (0, 1, 2, 3, 4, 5, 6 karakterlik girdiler)
- 5KB rastgele ikili veri (encode çıktısı tam eşleşme)
- Round-trip testi: encode → decode sonucu orijinal dosyayla bit-bit aynı (`diff` ile doğrulandı)

```bash
$ base64-cli encode "abc"
YWJj
$ echo -n "abc" | base64
YWJj
```

## Nasıl çalışır?

Base64, her 3 byte'lık (24 bit) girdiyi 4 karaktere (her biri 6 bit
temsil eder) çevirir. Girdi 3'e tam bölünmüyorsa, son grup 1 veya 2
byte olur ve eksik kısım `=` dolgu karakteriyle tamamlanır (veya
`--no-padding` ile tamamen atlanır). Decode işlemi bu süreci tersine
çevirir — her karakter alfabe tablosunda aranıp 6-bit değerine
dönüştürülür ve byte'lar yeniden birleştirilir.

## Lisans

MIT


---

> Made in [discord.gg/codeshare](https://discord.gg/codeshare) · [astra-dev.com.tr](https://astra-dev.com.tr)
