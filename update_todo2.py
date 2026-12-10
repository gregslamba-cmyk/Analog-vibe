import re
with open('/home/greg/Documenti/analog-vibes/doit.txt', 'r') as f:
    content = f.read()
# Mark PILOT-1176-GREEN-01 as completed if not already
old = '- [ ] `PILOT-1176-GREEN-01`'
new = '- [x] `PILOT-1176-GREEN-01`'
if old in content:
    content = content.replace(old, new)
    with open('/home/greg/Documenti/analog-vibes/doit.txt', 'w') as f:
        f.write(content)
    print('PILOT-1176 marked as completed')
else:
    print('PILOT-1176 already completed or not found')
