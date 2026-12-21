import '../protocol/link.g.dart';

/// The notification for an account that needs the user (SPEC 8.6). It only points to the
/// app: the app's own screen draws the step.
String needsUserText(NeedsUserMessage message, List<AppEntry> apps) {
  final title = apps.where((app) => app.name == message.app).firstOrNull?.title ?? message.app;
  final step = message.step;
  final kind = step is Map<String, dynamic> ? step['kind'] : null;
  return switch (kind) {
    'login' => '$title: sign in to ${message.account}.',
    'code' => '$title: type the code for ${message.account}.',
    'qr' => '$title: link ${message.account}.',
    _ => '$title needs you for ${message.account}.',
  };
}
