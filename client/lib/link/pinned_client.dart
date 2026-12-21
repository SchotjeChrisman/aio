import 'dart:convert';
import 'dart:io';

import 'device_identity.dart';
import 'self_signed_certificate.dart';

/// This device's key and certificate for mutual TLS, with no trusted roots: every server
/// certificate then fails normal verification and reaches a pin check, so a certificate some
/// public authority signed is never accepted by itself.
SecurityContext deviceSecurityContext(DeviceIdentity identity) => SecurityContext(withTrustedRoots: false)
  ..useCertificateChainBytes(utf8.encode(identity.certificatePem))
  ..usePrivateKeyBytes(utf8.encode(identity.privateKeyPem));

/// An HttpClient that shows [identity]'s certificate and accepts only the server whose
/// certificate has [fingerprint]. [onPinRefused] hears of a server that showed another one.
HttpClient pinnedHttpClient(DeviceIdentity identity, String fingerprint, {void Function()? onPinRefused}) =>
    HttpClient(context: deviceSecurityContext(identity))
      ..badCertificateCallback = (certificate, host, port) {
        final isPinned = certificateFingerprint(certificate.der) == fingerprint.toLowerCase();
        if (!isPinned) onPinRefused?.call();
        return isPinned;
      };
