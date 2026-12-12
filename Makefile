.PHONY: test run install

install:
	pip install -e .

test:
	PYTHONPATH=src python -m unittest discover -s tests -v

run:
	python -m call_of_duty_warzone_settings --list
# rwqg-4804
