"use client";

import { useTranslations } from "next-intl";

export default function Error({
  error,
  reset,
}: {
  error: Error;
  reset: () => void;
}) {
  const t = useTranslations("Metadata");

  return (
    <div className="flex min-h-screen flex-col items-center justify-center bg-white p-4 text-center">
      <h2 className="text-xl font-bold text-slate-900">Terjadi kesalahan</h2>
      <p className="mt-2 text-sm text-slate-600">{error.message}</p>
      <button
        onClick={() => reset()}
        className="mt-4 rounded-lg bg-brand-600 px-4 py-2 text-sm text-white hover:bg-brand-700"
      >
        Coba lagi
      </button>
    </div>
  );
}
