# Mulai menggunakan Outro

Outro adalah nama baru ExitFloor. Kontrak Soroban sudah diuji di Stellar testnet pada 15 Desember 2026. Nama teknis kontrak dan tautan bukti tetap memakai ExitFloor.

Buka `Outro.html` dari paket demo atau ikuti panduan [README](README.md#how-to-run) untuk menjalankan aplikasi lokal. Masukkan 801 tBILL agar terlihat kekurangan 0,01 tUSD. Pilih **Max safe**, lalu **Simulate exit** dan **Buyer A**. Simulasi ini berjalan tanpa dompet dan tidak mengirim transaksi.

Pilih **Testnet app** lalu **Verify demo order** untuk memeriksa hasil penjualan di Stellar tanpa dompet. Jika data order tidak tersedia, aplikasi mencoba memeriksa empat transaksi historis. Untuk memakai dompet, jalankan aplikasi lewat server lokal atau HTTPS dan pilih Stellar Testnet. Penandatanganan melalui ekstensi dompet belum diuji langsung.

## 1. Siapkan folder

1. Ekstrak ZIP. Buka direktori yang langsung memuat `AGENTS.md` dan `BLUEPRINT.md` di WSL/Ubuntu atau IDE. Jika proyek sudah ada, gabungkan isi secara selektif. Pertahankan instruksi dan perubahan milikmu yang sudah ada.
2. Pilih satu alat yang mengerjakan kontrak pada satu waktu. Untuk Codex ada `AGENTS.md`. Untuk Claude Code ada `CLAUDE.md`. Di AGY atau alat lain, masukkan prompt di bawah dan pastikan alat mendapat akses ke folder yang sama.
3. Jalankan `python3 tools/check_vectors.py` dari folder tersebut. Hasil acuan adalah `PASS  7 books / 40281 allocation checks` diikuti `PASS  15309 small books: binary search equals linear scan` (checker di repo ini ditulis ulang; angka lama 27376 berasal dari checker yang tidak ikut dalam kit). Ini pengujian hitungan, bukan pengujian blockchain. Jika menggunakan Windows, jalankan perintah Linux di WSL.
4. M0 sampai M6 sudah dijalankan. Gunakan `bash scripts/check.sh` untuk menguji kontrak secara lokal. Menjalankan ulang M6 akan membuat transaksi testnet baru.

## 2. Arsip prompt implementasi kontrak awal

```text
Implement the ExitFloor smart contract in this repository. Work through M0–M5 in AGENTS.md. Read README.md, BLUEPRINT.md, docs/ACCEPTANCE.md, spec/vectors.json and EVIDENCE.md before editing. Inspect the existing checkout and preserve my changes. Respond to me in Indonesian. Keep code identifiers and public repository documentation in English.

Start with a brief plan, then execute it. Build the actual Rust/Soroban crate and tests. Use the verified Protocol 30 baseline, the official SDK APIs and the smallest understandable module structure. Keep the economic engine in pure Rust. The offline Python checker is an independent reference and must not be used by the contract.

Treat the blueprint as the acceptance contract. Check every single buyer exclusion during sealing. Evaluate only the actual live mask at settlement, bind the signed minimum, and reject stale routes. Keep buyer cash isolated by order and use separate claims. The seller never escrows the base token. No implicit size change, broad approvals or admin bypasses.

Start with failing tests for 800 versus 801 and a revoked A. Prove that a failed final payment rolls all trade effects back. Test exact authorization, refunds, expiry, duplicate calls and two simultaneous orders. Use the golden data without changing it to fit the implementation. Keep each milestone reviewable. Run the gates in AGENTS.md and report real results. A missing tool is a blocker for its check, not a passing check. Continue any independent work.

Deliver a local one-command demo and truthful evidence. Do not deploy, publish, push, use mainnet, collect private keys or add a UI, agent service or unrelated dependencies. If blocked, explain what remains with file paths and exact commands. Do not end after planning.
```

## 3. Prompt untuk pemeriksaan independen

Setelah agen implementasi selesai, buka sesi baru di direktori yang sama. Gunakan alat kedua dalam mode baca saja.

```text
Review the actual ExitFloor Rust contract against BLUEPRINT.md and docs/ACCEPTANCE.md. Do not modify the working tree's source files or contact a public chain. Run local tests when available. Trace the seller and maker authorization trees, exact token deltas, end-of-life claims, expiration boundary, stale route and single-loss model. Verify Qmax independently on small books and inspect whether the failure test reaches the final quote transfer. Identify any gaps in ledger storage lifetime, accounting or replay protection. Report findings in Indonesian by severity, with locations, specific evidence and the smallest corrective test. Separate confirmed defects from unverified assumptions. State what was not run. If none are found, list residual risks.
```

## 4. Prompt testnet setelah kontrak lulus pemeriksaan

Gunakan hanya bila kamu memang ingin menjalankan demo publik dengan identitas uji. Identitas yang dipakai harus khusus testnet. Jangan tempel secret key ke percakapan.

```text
Execute M6 according to docs/TESTNET.md on Stellar TESTNET only, using disposable test identities and synthetic assets. Confirm the network and build hash before submitting anything. If the testnet or required local credentials are unavailable, prepare the runnable testnet scripts and record the blocker. Never use mainnet, real assets or borrowed evidence. Demonstrate authorization revocation by the actual issuer, a fresh B+C plan, exact payout and claims. Distinguish RPC simulation from transactions included in a ledger. Update EVIDENCE.md and README.md only with independently checkable results. Report in Indonesian.
```

## 5. Checklist pemilik

- Target 1.000 unit, minimum rata-rata 0,97. Kontrak menolak 801 dan menerima 800 dengan tiga penawaran contoh.
- Cabut izin A setelah `seal`. Rute lama harus ditolak. Penjual menyetujui rute baru B+C. Setiap pembeli yang tersisa mendapat 400 tBILL dan penjual menerima 776 tUSD.
- A bisa mengklaim 594 tUSD meskipun izin tBILL dicabut. C bisa mengklaim 192. B tidak punya sisa. Saldo kewajiban order kembali nol.
- Jika hak menerima tUSD penjual bermasalah, kedua pengiriman tBILL harus ikut batal. Deposit terdahulu tetap tercatat.
- Pastikan laporan membedakan model matematika, uji kontrak lokal, simulasi RPC dan transaksi testnet. Jangan izinkan agen menyebut kontrak sudah diaudit atau transaksi pasti berhasil.
