# SaaS i18n Template (Next.js + next-intl)

Template SaaS modern, siap produksi, dengan dukungan **multi-bahasa (i18n)** bawaan. Dibangun dengan Next.js App Router, TypeScript, Tailwind CSS, dan next-intl.

## Bahasa yang didukung
- `en` – English (default)
- `id` – Bahasa Indonesia
- `es` – Español

## Fitur
- ✅ Routing berbahasa: `/en`, `/id`, `/es`
- ✅ Landing page (Hero, Features, Pricing)
- ✅ Halaman Login & Register
- ✅ Halaman Dashboard
- ✅ Bahasa dapat diganti tanpa reload paksa (per locale)
- ✅ Tailwind CSS + komponen UI reusable
- ✅ Metadata SEO per locale
- ✅ Middleware untuk deteksi & redirect bahasa

## Struktur project
```
saas-i18n-template/
├── messages/
│   ├── en.json     # English
│   ├── id.json     # Bahasa Indonesia
│   └── es.json     # Español
├── middleware.ts   # next-intl middleware
├── src/
│   ├── app/
│   │   ├── [locale]/
│   │   │   ├── layout.tsx        # Layout per locale
│   │   │   ├── page.tsx          # Home
│   │   │   ├── login/page.tsx    # Login
│   │   │   ├── register/page.tsx # Register
│   │   │   ├── dashboard/page.tsx# Dashboard
│   │   │   └── pricing/page.tsx  # Pricing
│   │   ├── globals.css
│   │   └── page.tsx              # Root redirect ke default locale
│   ├── components/
│   │   ├── Navbar.tsx
│   │   ├── Footer.tsx
│   │   ├── Hero.tsx
│   │   ├── Features.tsx
│   │   ├── LocaleSwitcher.tsx
│   │   └── ui.tsx
│   ├── i18n/
│   │   ├── routing.ts            # Konfigurasi locale
│   │   └── request.ts            # Config next-intl server
│   └── lib/
│       └── utils.ts              # cn() helper
├── next.config.mjs
├── tailwind.config.ts
├── postcss.config.mjs
├── tsconfig.json
├── package.json
└── README.md
```

## Mulai cepat

```bash
# 1. Masuk ke folder project
cd saas-i18n-template

# 2. Install dependensi
npm install

# 3. Jalankan development server
npm run dev

# 4. Buka http://localhost:3000
```

## Menambah bahasa baru

1. Buat file `messages/<locale>.json` (contoh: `fr.json`) dengan kunci yang sama seperti `en.json`.
2. Tambahkan locale ke `src/i18n/routing.ts`:
   ```ts
   export const routing = defineRouting({
     locales: ['en', 'id', 'es', 'fr'],
     defaultLocale: 'en',
     localePrefix: 'always',
   })
   ```
3. Restart development server.

## Build & Produksi

```bash
npm run build
npm run start
```

## Deploy (Vercel)

1. Push ke GitHub.
2. Impor repo ke Vercel.
3. Build command otomatis terdeteksi sebagai Next.js.
4. Deploy selesai.

## Lisensi

MIT – bebas digunakan untuk projek pribadi maupun komersial.
