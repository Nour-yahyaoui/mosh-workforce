import ConsoleApp from '@/components/ConsoleApp'

// The console is a client-only operator surface: it talks to a user-configured
// server URL from the browser, so the shell renders on the client.
export default function Page() {
  return <ConsoleApp />
}
