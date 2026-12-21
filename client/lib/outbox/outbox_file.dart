import 'dart:io';

const _folderName = 'aio';
const _fileName = 'outbox.sqlite';

/// Where the outbox file lives: the user's data folder on Linux and macOS, the app's own
/// files folder on Android.
// ponytail: worked out by hand; path_provider when the phone build needs more places.
File outboxFile() {
  final home = Platform.environment['HOME'];
  final Directory folder;
  if (Platform.isAndroid) {
    // The app's cache folder sits in its private data folder.
    folder = Directory('${Directory.systemTemp.parent.path}/files');
  } else if (Platform.isMacOS) {
    folder = Directory('$home/Library/Application Support/$_folderName');
  } else {
    final dataHome = Platform.environment['XDG_DATA_HOME'] ?? '$home/.local/share';
    folder = Directory('$dataHome/$_folderName');
  }
  folder.createSync(recursive: true);
  return File('${folder.path}/$_fileName');
}
