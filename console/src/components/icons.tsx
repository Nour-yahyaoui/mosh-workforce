// Inline SVG icons (no external dependency), ported from the Vue console.

type IconProps = { className?: string; style?: React.CSSProperties }

const svg = (children: React.ReactNode, props?: IconProps) => (
  <svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="2"
    strokeLinecap="round"
    strokeLinejoin="round"
    className={props?.className}
    style={props?.style}
    aria-hidden="true"
  >
    {children}
  </svg>
)

export const IconBrain = (p?: IconProps) =>
  svg(
    <>
      <path d="M12 5a3 3 0 0 0-3 3v8a3 3 0 0 0 3 3" />
      <path d="M12 5a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3" />
      <path d="M9 8a3 3 0 0 0-3 3v3a3 3 0 0 0 3 3" />
      <path d="M15 8a3 3 0 0 1 3 3v3a3 3 0 0 1-3 3" />
    </>,
    p,
  )

export const IconChat = (p?: IconProps) =>
  svg(
    <path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z" />,
    p,
  )

export const IconUsers = (p?: IconProps) =>
  svg(
    <>
      <path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2" />
      <circle cx="9" cy="7" r="4" />
      <path d="M23 21v-2a4 4 0 0 0-3-3.87" />
      <path d="M16 3.13a4 4 0 0 1 0 7.75" />
    </>,
    p,
  )

export const IconWrench = (p?: IconProps) =>
  svg(
    <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z" />,
    p,
  )

export const IconFile = (p?: IconProps) =>
  svg(
    <>
      <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
      <path d="M14 2v6h6" />
    </>,
    p,
  )

export const IconActivity = (p?: IconProps) => svg(<path d="M22 12h-4l-3 9L9 3l-3 9H2" />, p)

export const IconSettings = (p?: IconProps) =>
  svg(
    <>
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
    </>,
    p,
  )

export const IconRefresh = (p?: IconProps) =>
  svg(
    <>
      <path d="M23 4v6h-6" />
      <path d="M1 20v-6h6" />
      <path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15" />
    </>,
    p,
  )

export const IconChart = (p?: IconProps) =>
  svg(
    <>
      <path d="M3 3v18h18" />
      <rect x="7" y="11" width="3" height="6" />
      <rect x="12" y="7" width="3" height="10" />
      <rect x="17" y="13" width="3" height="4" />
    </>,
    p,
  )

export const IconBolt = (p?: IconProps) =>
  svg(<path d="M13 2 3 14h7l-1 8 10-12h-7l1-8z" />, p)

export const IconDownload = (p?: IconProps) =>
  svg(
    <>
      <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
      <path d="M7 10l5 5 5-5" />
      <path d="M12 15V3" />
    </>,
    p,
  )

export const IconCheck = (p?: IconProps) =>
  svg(<path d="M20 6 9 17l-5-5" />, p)

export const IconPlus = (p?: IconProps) =>
  svg(
    <>
      <path d="M12 5v14" />
      <path d="M5 12h14" />
    </>,
    p,
  )

export const IconTrash = (p?: IconProps) =>
  svg(
    <>
      <path d="M3 6h18" />
      <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
      <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
    </>,
    p,
  )

// Full-page gate used before the console mounts (avoids hydration flashes).
export const IconBrainLarge = () => (
  <svg
    viewBox="0 0 24 24"
    width="28"
    height="28"
    fill="none"
    stroke="currentColor"
    strokeWidth="2"
    strokeLinecap="round"
    strokeLinejoin="round"
  >
    <path d="M12 5a3 3 0 0 0-3 3v8a3 3 0 0 0 3 3" />
    <path d="M12 5a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3" />
    <path d="M9 8a3 3 0 0 0-3 3v3a3 3 0 0 0 3 3" />
    <path d="M15 8a3 3 0 0 1 3 3v3a3 3 0 0 1-3 3" />
  </svg>
)
