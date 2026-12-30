'use strict';

const secret = process.env.ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET?.trim();
if (secret) {
  console.log('Google Desktop sign-in configuration supplied for this build.');
} else if (process.env.ARISA32_ALLOW_UNCONFIGURED_GOOGLE === '1') {
  console.warn('Building without Google sign-in configuration. This package is for development tests only.');
} else {
  console.error('Google Desktop sign-in configuration is missing. Set ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET before building a package. For development tests only, set ARISA32_ALLOW_UNCONFIGURED_GOOGLE=1.');
  process.exitCode = 1;
}
