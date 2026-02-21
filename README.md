# Belajar Rust Template dengan Handlebars

Selamat datang di repositori belajar Rust menggunakan `handlebars` untuk templating! Proyek ini berisi kumpulan contoh kode dan pengujian yang mendemonstrasikan berbagai fitur dari library `handlebars` di Rust.

Dokumen ini akan merangkum semua konsep yang telah dipelajari, dari dasar hingga fitur lanjutan.

## Daftar Isi 📜

*   [Pendahuluan 🦀](#pendahuluan-)
*   [Setup Proyek ⚙️](#setup-proyek-️)
*   [Dasar-Dasar Template 📄](#dasar-dasar-template-)
*   [Bekerja dengan Data 📊](#bekerja-dengan-data-)
*   [Logika Kontrol di Template 🧠](#logika-kontrol-di-template-)
*   [Template Lanjutan ✨](#template-lanjutan-)
*   [Custom Helper 💪](#custom-helper-)

---

## Pendahuluan 🦀

Proyek ini bertujuan untuk mempelajari cara menggunakan `handlebars` sebagai *template engine* di Rust. `handlebars` memungkinkan kita memisahkan logika aplikasi dari tampilan (HTML), sehingga kode menjadi lebih bersih dan mudah dikelola.

| Topik               | Deskripsi                                                                 |
| ------------------- | ------------------------------------------------------------------------- |
| **Bahasa**          | Rust                                                                      |
| **Library Utama**   | `handlebars` untuk templating                                             |
| **Serialisasi Data**| `serde` dan `serde_json` untuk menyediakan data ke template               |
| **Tujuan**          | Memahami cara merender HTML secara dinamis dari data di aplikasi Rust.    |

---

## Setup Proyek ⚙️

Proyek ini menggunakan Cargo, *package manager* dan *build system* dari Rust. Semua dependensi didefinisikan dalam file `Cargo.toml`.

Untuk menjalankan semua pengujian dan melihat contoh-contoh bekerja:

```bash
cargo test
```

| Perintah      | Deskripsi                                                               |
| ------------- | ----------------------------------------------------------------------- |
| `cargo test`  | Menjalankan semua *unit test* yang ada di dalam file `src/main.rs`.     |
| `cargo build` | Meng-kompilasi proyek.                                                  |
| `cargo run`   | Menjalankan aplikasi utama (saat ini hanya mencetak "Hello, world!").   |

---

## Dasar-Dasar Template 📄

Bagian ini mencakup cara paling dasar untuk membuat dan merender template.

| Konsep                  | Sintaks Handlebars        | Contoh Kode Rust (`src/main.rs`)                                        |
| ----------------------- | ------------------------- | ----------------------------------------------------------------------- |
| **Variabel Sederhana**  | `{{namaVariabel}}`        | `handlebars.register_template_string("hello", "Hello, {{name}}")`       |
| **Variabel Bersarang**  | `{{objek.properti}}`      | `handlebars.register_template_string("h", "{{person.first_name}}")`     |
| **File Template Eksternal** | (tidak ada sintaks khusus) | `handlebars.register_template_file("hello", "templates/hello.mustache")`|
| **HTML Escape (Nonaktif)** | `{{{namaVariabel}}}`   | `handlebars.register_template_string("hello", "Hello, {{{name}}}")`     |

---

## Bekerja dengan Data 📊

`handlebars` dapat menerima berbagai format data. Dengan bantuan `serde`, kita bisa menggunakan struct Rust secara langsung.

| Tipe Data           | Deskripsi                                                        | Contoh Kode Rust (`src/main.rs`)                                         |
| ------------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------ |
| **`HashMap`**       | Cara sederhana untuk data key-value.                             | `let mut data = HashMap::new(); data.insert("name", "Ibrohim");`         |
| **Struct dengan `serde`** | Menggunakan `#[derive(Serialize)]` pada struct. Kode lebih rapi dan aman. | `#[derive(Serialize)] struct Person { ... }`                             |
| **`serde_json::json!`** | Membuat data JSON secara dinamis untuk template. Sangat fleksibel. | `let data = json!({ "name": "Ibrohim" });`                               |

---

## Logika Kontrol di Template 🧠

Kita bisa menambahkan logika sederhana di dalam template seperti kondisional dan perulangan.

| Helper Blok | Sintaks Handlebars              | Deskripsi                                                      |
| ----------- | ------------------------------- | -------------------------------------------------------------- |
| **`#if`**   | `{{#if variabel}}...{{/if}}`    | Menampilkan blok jika `variabel` bernilai `true` (atau ada).   |
| **`unless`**| `{{#unless variabel}}...{{/unless}}` | Kebalikan dari `#if`. Menampilkan blok jika `variabel` `false`. |
| **`#each`** | `{{#each array}}...{{/each}}`  | Melakukan iterasi (loop) pada setiap elemen dalam sebuah array. |

**Contoh `#each`**:
```hbs
<ul>
    {{#each hobbies}}
        <li>{{@index}} - {{this}}</li>
    {{/each}}
</ul>
```

---

## Template Lanjutan ✨

Fitur ini membantu mengelola template yang kompleks dan menghindari duplikasi kode.

| Fitur         | Sintaks Handlebars              | Deskripsi                                                                      |
| ------------- | ------------------------------- | ------------------------------------------------------------------------------ |
| **Partials**  | `{{> namaPartial}}`             | Menyisipkan template lain (partial) ke dalam template saat ini. Contoh: `footer.mustache`. |
| **`#with`**   | `{{#with object}}...{{/with}}` | Mengubah konteks data ke dalam sebuah objek, sehingga propertinya bisa diakses langsung. |

**Contoh Partials**:
Di `blog.mustache`, kita bisa menyisipkan header dan footer:
```hbs
{{> layout/header}}
<h1>{{title}}</h1>
<p>{{content}}</p>
{{> layout/footer}}
```

---

## Custom Helper 💪

Jika fungsionalitas bawaan tidak cukup, kita bisa membuat fungsi helper sendiri untuk memanipulasi data atau format di dalam template.

| Metode Pembuatan   | Deskripsi                                                        | Contoh Kode Rust (`src/main.rs`)                                       |
| ------------------ | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| **Implementasi Trait `HelperDef`** | Cara manual untuk membuat helper yang kompleks. | `struct DoubleNumber; impl HelperDef for DoubleNumber { ... }`        |
| **Makro `handlebars_helper!`**   | Cara cepat dan mudah untuk membuat helper sederhana. | `handlebars_helper!(uppercase: |s: str| s.to_uppercase());` |

**Contoh Penggunaan di Template**:
```hbs
<p>Double of {{number}} is {{double number}}</p>
<p>Hello, {{uppercase name}}</p>
```
