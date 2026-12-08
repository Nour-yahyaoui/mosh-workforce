//! mosh-sandbox — Path jail, command runner and resource limits.
//!
//! Owns the safety boundary: canonicalising every path and rejecting anything that
//! escapes the project root (`..`, symlinks, absolute paths, Windows prefixes), the
//! command runner with timeouts and output caps, the child-process environment
//! whitelist, and the cloud-mode container limits.
//!
//! Both cloud and local modes go through here, so a tool cannot bypass the jail.
