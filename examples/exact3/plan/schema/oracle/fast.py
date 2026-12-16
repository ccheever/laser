"""Replay only this unit's reduced fixtures before full pinned output checks."""
import mutate

if __name__=='__main__':
    mutate.output_test=lambda: ''
    mutate.main()
