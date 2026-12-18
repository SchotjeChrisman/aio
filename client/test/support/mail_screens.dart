/// Screen documents like the Mail app's, written as the runner sends them.
library;

Map<String, dynamic> inboxDocument({int version = 1, String firstSubject = 'Dinner on Friday?'}) => {
  'screen': 'mail/inbox',
  'version': version,
  'catalog': 1,
  'root': 'page',
  'state': {
    'threads': [
      {'sender': 'Mara Lind', 'subject': firstSubject, 'time': '09:41', 'unread': true, 'screen': 'mail/thread/t1'},
      {'sender': 'City Library', 'subject': 'Your loan ends', 'time': '08:12', 'unread': false, 'screen': 'mail/thread/t2'},
    ],
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'rows'],
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'Desktop',
        'trail': ['Mail'],
        'title': 'Inbox',
      },
    },
    'rows': {
      'type': 'List',
      'props': {
        'items': {r'$state': '/threads'},
        'template': 'row',
      },
    },
    'row': {
      'type': 'MailRow',
      'props': {
        'sender': {r'$item': '/sender'},
        'subject': {r'$item': '/subject'},
        'time': {r'$item': '/time'},
        'unread': {r'$item': '/unread'},
      },
      'on': {
        'press': {
          'action': 'navigate',
          'params': {
            'screen': {r'$item': '/screen'},
          },
        },
      },
    },
  },
};

const markReadOperations = [
  {'op': 'replace', 'path': '/thread/unread', 'value': false},
  {'op': 'replace', 'path': '/thread/read', 'value': true},
];

/// A thread with one of "Mark as read" and "Mark as unread" shown, a draft reply bound to
/// its state, and an `open` event on the Screen.
Map<String, dynamic> threadDocument({int version = 1, bool unread = true, List<Map<String, dynamic>>? extra}) => {
  'screen': 'mail/thread/t1',
  'version': version,
  'catalog': 1,
  'root': 'page',
  'state': {
    'thread': {'id': 't1', 'subject': 'Dinner on Friday?', 'unread': unread, 'read': !unread},
    'draft': {'text': ''},
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'markRead', 'markUnread', 'reply', 'send', 'back', ...?extra?.map((e) => e['id'])],
      'on': {
        'open': {
          'action': 'mail.opened',
          'params': {
            'thread': {r'$state': '/thread/id'},
          },
        },
      },
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'Desktop',
        'trail': ['Mail', 'Inbox'],
        'title': {r'$state': '/thread/subject'},
      },
    },
    'markRead': {
      'type': 'Button',
      'props': {'kind': 'Quiet', 'label': 'Mark as read'},
      'visible': {r'$state': '/thread/unread'},
      'on': {
        'press': {
          'action': 'mail.mark_read',
          'params': {
            'thread': {r'$state': '/thread/id'},
          },
          'optimistic': markReadOperations,
        },
      },
    },
    'markUnread': {
      'type': 'Button',
      'props': {'kind': 'Quiet', 'label': 'Mark as unread'},
      'visible': {r'$state': '/thread/read'},
    },
    'reply': {
      'type': 'TextField',
      'props': {
        'label': 'Reply',
        'value': {r'$bindState': '/draft/text'},
      },
    },
    'send': {
      'type': 'Button',
      'props': {'kind': 'Primary', 'label': 'Send'},
      'on': {
        'press': {
          'action': 'mail.reply',
          'params': {
            'text': {r'$state': '/draft/text'},
          },
        },
      },
    },
    'back': {
      'type': 'Button',
      'props': {'kind': 'Secondary', 'label': 'Back to inbox'},
      'on': {
        'press': {'action': 'back'},
      },
    },
    for (final element in extra ?? const <Map<String, dynamic>>[]) element['id'] as String: element['element'],
  },
};
