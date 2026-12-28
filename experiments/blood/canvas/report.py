import csv
from statistics import median, mean

for scale in ('1','2'):
    runs = []
    for index in range(1,6):
        with open(f'run{index}.csv') as stream:
            rows = [r for r in csv.DictReader(stream) if r['scale']==scale]
        assert [int(r['frame']) for r in rows] == list(range(40))
        frames = rows[10:]
        times = sorted(float(r['complete_ms']) for r in frames)
        runs.append([mean(int(r['segments']) for r in frames),
                     sorted(float(r['update_ms']) for r in frames)[15],
                     times[15], times[28], times[-1]])
    print(scale+'x: segments, update median, complete median, p95, max (ms)')
    for row in runs:
        print(' '.join(f'{v:.3f}' for v in row))
    print('median of runs:', *(round(median(col),3) for col in zip(*runs)))
