import { useId } from 'react';

interface TaraLogoProps {
  size?: number;
  className?: string;
}

export function TaraLogo({ size = 40, className = '' }: TaraLogoProps) {
  const uid = useId().replace(/:/g, '');
  const bgId = `tara-bg-${uid}`;
  const ringId = `tara-ring-${uid}`;
  const shieldId = `tara-shield-${uid}`;
  const stemId = `tara-stem-${uid}`;

  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      viewBox="0 0 64 64"
      fill="none"
      className={className}
      aria-label="TARA Logo"
    >
      <defs>
        <linearGradient id={bgId} x1="6" y1="6" x2="58" y2="58" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#0f172a" />
          <stop offset="55%" stopColor="#111c3a" />
          <stop offset="100%" stopColor="#1e1b4b" />
        </linearGradient>
        <linearGradient id={ringId} x1="8" y1="6" x2="56" y2="58" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#22d3ee" />
          <stop offset="50%" stopColor="#6366f1" />
          <stop offset="100%" stopColor="#10b981" />
        </linearGradient>
        <linearGradient id={shieldId} x1="16" y1="14" x2="48" y2="52" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#22d3ee" stopOpacity="0.22" />
          <stop offset="100%" stopColor="#6366f1" stopOpacity="0.12" />
        </linearGradient>
        <linearGradient id={stemId} x1="20" y1="22" x2="44" y2="46" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#f8fafc" />
          <stop offset="100%" stopColor="#cbd5e1" />
        </linearGradient>
      </defs>
      <rect x="3" y="3" width="58" height="58" rx="16" fill={`url(#${bgId})`} stroke={`url(#${ringId})`} strokeWidth="2" />
      <circle cx="32" cy="34" r="20" stroke="#38bdf8" strokeOpacity="0.18" strokeWidth="1" strokeDasharray="3 3" />
      <line x1="23.5" y1="18.5" x2="20" y2="12.5" stroke="#22d3ee" strokeWidth="2.2" strokeLinecap="round" />
      <line x1="40.5" y1="18.5" x2="44" y2="12.5" stroke="#818cf8" strokeWidth="2.2" strokeLinecap="round" />
      <circle cx="20" cy="12.5" r="2" fill="#22d3ee" />
      <circle cx="44" cy="12.5" r="2" fill="#818cf8" />
      <path
        d="M32 13.5 L48.5 19.8 V32.2 C48.5 41.8 41.4 48.7 32 52.2 C22.6 48.7 15.5 41.8 15.5 32.2 V19.8 Z"
        fill={`url(#${shieldId})`}
        stroke={`url(#${ringId})`}
        strokeWidth="1.8"
        strokeLinejoin="round"
      />
      <path
        d="M21.5 25.5 H42.5 M32 25.5 V43.5"
        stroke={`url(#${stemId})`}
        strokeWidth="4.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle cx="44.5" cy="43.5" r="8" fill="#0f172a" stroke="#10b981" strokeWidth="2" />
      <path
        d="M41.2 43.6 L43.4 45.8 L48 41.2"
        stroke="#34d399"
        strokeWidth="2.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
