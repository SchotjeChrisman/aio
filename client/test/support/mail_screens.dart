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

/// The inbox as the Mail app sends it (apps/mail/src/inbox.rs), with the approved
/// screens' rows.
Map<String, dynamic> appInboxDocument() => {
  'screen': 'mail/inbox',
  'version': 1,
  'catalog': 1,
  'root': 'page',
  'state': {
    'threads': [
      {'sender': 'Mara Lind', 'subject': 'Dinner on Friday?', 'time': '09:41', 'unread': true, 'screen': 'mail/thread/1'},
      {'sender': 'City Library', 'subject': 'Your loan ends in three days', 'time': '08:12', 'unread': true, 'screen': 'mail/thread/2'},
      {'sender': 'Rent Office', 'subject': 'Annual statement', 'time': 'Mon', 'unread': true, 'screen': 'mail/thread/3'},
      {'sender': 'Jonas', 'subject': 'Photos from the weekend', 'time': 'Sun', 'unread': false, 'screen': 'mail/thread/4'},
    ],
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'threads'],
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'App',
        'trail': ['Mail'],
        'title': 'Inbox',
        'note': '3 unread',
      },
    },
    'threads': {
      'type': 'List',
      'props': {
        'items': {r'$state': '/threads'},
        'template': 'thread',
      },
    },
    'thread': {
      'type': 'MailRow',
      'props': {
        'sender': {r'$item': '/sender'},
        'subject': {r'$item': '/subject'},
        'time': {r'$item': '/time'},
        'unread': {r'$item': '/unread'},
        'selected': false,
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

const _approvedThread = [
  ('Mara Lind', 'mara@lind.example', 'to you, Tom, Jonas', '09:41',
      '<p>Hi, shall we have dinner on Friday? I found a place near the harbour that opens at 19:30.</p>'),
  ('Tom Becker', 'tom@becker.example', 'to all', '09:58',
      '<p>I am in. Can we make it 20:00? My train gets in at 19:40.</p>'),
  ('You', 'you@example.org', 'to all', '10:05', '<p>20:00 works for me. Shall I bring the photos from the weekend?</p>'),
  ('Mara Lind', 'mara@lind.example', 'to all', '10:12',
      '<p>20:00 it is. I will book a table for four.<br>The menu is attached &amp; &lt;printed&gt;.</p>'),
];

Map<String, dynamic> _markButton({required bool read}) => {
  'type': 'IconButton',
  'props': {
    'kind': 'Plain',
    'icon': read ? 'mail-unread' : 'mail-read',
    'label': read ? 'Mark as read' : 'Mark as unread',
    'disabled': false,
  },
  'on': {
    'press': {
      'action': 'mail.mark_read',
      'params': {'read': read, 'thread': 1},
      'optimistic': [
        {'op': 'replace', 'path': '/thread/unread', 'value': !read},
        {'op': 'replace', 'path': '/thread/read', 'value': read},
      ],
    },
  },
  'visible': {r'$state': read ? '/thread/unread' : '/thread/read'},
};

/// Thread 1 as the Mail app sends it (apps/mail/src/thread.rs), with the approved
/// screens' mails, read.
Map<String, dynamic> appThreadDocument() => {
  'screen': 'mail/thread/1',
  'version': 1,
  'catalog': 1,
  'root': 'page',
  'state': {
    'thread': {
      'subject': 'Dinner on Friday?',
      'count': '${_approvedThread.length} mails',
      'unread': false,
      'read': true,
      'messages': [
        for (final (sender, address, recipients, time, body) in _approvedThread)
          {'sender': sender, 'address': address, 'recipients': recipients, 'time': time, 'body': body},
      ],
    },
  },
  'elements': {
    'page': {
      'type': 'Screen',
      'props': {},
      'children': ['header', 'content'],
    },
    'header': {
      'type': 'Header',
      'props': {
        'place': 'Deep',
        'trail': ['Mail', 'Inbox'],
        'title': {r'$state': '/thread/subject'},
      },
    },
    'content': {
      'type': 'Column',
      'props': {'gap': 14},
      'children': ['head', 'mails'],
    },
    'head': {
      'type': 'Row',
      'props': {'gap': 6},
      'children': ['subject', 'count', 'mark_read', 'mark_unread'],
    },
    'subject': {
      'type': 'Text',
      'props': {
        'text': {r'$state': '/thread/subject'},
        'muted': false,
        'size': 'Title',
      },
    },
    'count': {
      'type': 'Text',
      'props': {
        'text': {r'$state': '/thread/count'},
        'muted': true,
        'size': 'Note',
      },
    },
    'mark_read': _markButton(read: true),
    'mark_unread': _markButton(read: false),
    'mails': {
      'type': 'Column',
      'props': {'gap': 12},
      'children': [for (var index = 0; index < _approvedThread.length; index++) 'mail_$index'],
    },
    for (var index = 0; index < _approvedThread.length; index++)
      'mail_$index': {
        'type': 'Mail',
        'props': {
          for (final field in ['sender', 'address', 'recipients', 'time', 'body'])
            field: {r'$state': '/thread/messages/$index/$field'},
          'own': false,
        },
      },
  },
};
