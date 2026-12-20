# Languages

slotPlus can show its menus in another language. Pick one in
Settings > System > Language (the row shows once there's a language here).

To make a translation:

  1. Copy System/languages/English.xml into this folder and rename it
     after your language, such as Español.xml.
  2. Open it in a text editor and follow the notes at its top: change
     name="English" to your language's own name, then replace the English
     between <string ...> and </string> with your words.
  3. Choose it under Settings > System > Language. slotPlus starts again
     to change language.

Anything you leave in English, or empty, stays in English, so you can
translate a bit at a time. A file here wins over slotPlus's own file
for the same language.
