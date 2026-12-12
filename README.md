# katalon-taskapi-ibnufarhan

Tugas Katalon Studio Tema 5: **API Test Automation** untuk [FakeRESTApi](https://fakerestapi.azurewebsites.net/index.html).

Project ini menguji REST API FakeRESTApi pada dua kategori, **Books** dan **Authors**. Kedua kategori diuji dengan method **GET, POST, PUT, dan DELETE**. Skenarionya terdiri dari test positif (mengambil, menambah, mengubah, dan menghapus data) dan test negatif (data yang tidak ditemukan serta input dengan tipe data yang salah).

Setiap response divalidasi dari empat sisi:
- **Status code**, misalnya 200, 400, atau 404.
- **Response time**, dibandingkan dengan batas waktu dari profile.
- **Isi data**, yaitu nilai field sesuai data yang dikirim atau yang diharapkan.
- **Struktur data**, yaitu field wajib ada dan tipe datanya benar.

Teknik yang dipakai:
- **Object Repository** berisi request per endpoint. Request memakai variabel (`${id}`, `${title}`, dst.) sehingga satu request bisa dipakai dengan data yang berbeda.
- **Profiles** `default`, `Dev`, dan `Staging` berisi konfigurasi (base URL, nama environment, batas response time). Data test disimpan di variabel lokal test case.
- **Data Driven Testing** dengan data dari file Excel untuk mengambil beberapa buku berdasarkan id.
- **Test Suite** untuk menjalankan test per kategori (Functional), data driven, maupun semuanya sekaligus (Regression).

FakeRESTApi adalah API dummy. POST, PUT, dan DELETE mengembalikan response sukses, tetapi datanya tidak benar-benar tersimpan di server.

## Tools

- Katalon Studio 10
- FakeRESTApi (`https://fakerestapi.azurewebsites.net`)

## Cara menjalankan

1. Buka folder ini di Katalon Studio (**File > Open Project**).
2. Pilih profile yang akan dipakai (`default`, `Dev`, atau `Staging`).
3. Jalankan test suite `Test Suites/Suite/Regression Test/TS_Regression_API_Full`, lalu lihat hasilnya di **Log Viewer** atau folder **Reports**.
