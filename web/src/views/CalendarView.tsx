import { useMemo } from 'react';
import { LayoutGrid } from 'lucide-react';
import { useApp } from '../store';
import { monthName, tr, trf, weekdayShort } from '../i18n';
import { filteredCards } from '../selectors';
import { getDueState, todayStr } from '../utils';
import { PRIORITY_META } from '../constants';

export function CalendarView() {
  const { data, lang, ui, patchUi, openModal } = useApp();
  const year = ui.calendarYear;
  const month = ui.calendarMonth;

  const cards = useMemo(
    () => filteredCards(data, ui.kanbanFilter),
    [data, ui.kanbanFilter]
  );

  const firstDay = new Date(year, month - 1, 1);
  const daysInMonth = new Date(year, month, 0).getDate();
  const startOffset = (firstDay.getDay() + 6) % 7; // Monday first
  const today = todayStr();

  const cells: (number | null)[] = [];
  for (let i = 0; i < startOffset; i++) cells.push(null);
  for (let d = 1; d <= daysInMonth; d++) cells.push(d);
  while (cells.length % 7 !== 0) cells.push(null);

  function shiftMonth(delta: number) {
    let m = month + delta;
    let y = year;
    if (m < 1) {
      m = 12;
      y -= 1;
    } else if (m > 12) {
      m = 1;
      y += 1;
    }
    patchUi({ calendarMonth: m, calendarYear: y });
  }

  return (
    <div className="page calendar-page">
      <div className="page-inner">
        <div className="calendar-head">
          <div>
            <div className="page-title">{tr(lang, 'Calendar')}</div>
            <div className="muted small">
              {trf(lang, 'Month {0} / {1}', [monthName(lang, month), year])}
            </div>
          </div>
          <div className="header-spacer" />
          <div className="calendar-actions">
            <button className="btn btn-ghost btn-sm" onClick={() => shiftMonth(-1)}>
              {tr(lang, 'Prev')}
            </button>
            <button
              className="btn btn-soft btn-sm"
              onClick={() => {
                const n = new Date();
                patchUi({ calendarMonth: n.getMonth() + 1, calendarYear: n.getFullYear() });
              }}
            >
              {tr(lang, 'Today')}
            </button>
            <button className="btn btn-ghost btn-sm" onClick={() => shiftMonth(1)}>
              {tr(lang, 'Next')}
            </button>
            <button
              className="btn btn-primary btn-sm"
              onClick={() => patchUi({ viewMode: 'board' })}
            >
              <LayoutGrid size={16} /> {tr(lang, 'Back to board')}
            </button>
          </div>
        </div>

        <div className="calendar-grid">
          {Array.from({ length: 7 }).map((_, i) => (
            <div className="calendar-weekday" key={i}>
              {weekdayShort(lang, i)}
            </div>
          ))}
          {cells.map((day, idx) => {
            if (day === null) return <div className="calendar-cell empty" key={`e-${idx}`} />;
            const dateStr = `${String(year).padStart(4, '0')}-${String(month).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
            const isToday = dateStr === today;
            const dayCards = cards.filter((c) => c.due_date === dateStr);
            return (
              <div className={`calendar-cell ${isToday ? 'today' : ''}`} key={dateStr}>
                <div className="calendar-day">
                  <span className={isToday ? 'day-badge' : ''}>{day}</span>
                </div>
                <div className="calendar-day-cards">
                  {dayCards.slice(0, 3).map((card) => {
                    const state = getDueState(card.due_date, card.is_completed);
                    const color =
                      state === 'overdue'
                        ? 'rgba(244,63,94,0.85)'
                        : state === 'completed'
                          ? 'rgba(34,197,94,0.8)'
                          : PRIORITY_META[card.priority].color;
                    return (
                      <button
                        key={card.id}
                        className="calendar-chip"
                        style={{ background: color }}
                        title={card.title}
                        onClick={() => openModal({ type: 'cardDetail', id: card.id })}
                      >
                        {card.title}
                      </button>
                    );
                  })}
                  {dayCards.length > 3 && (
                    <span className="muted tiny">+{dayCards.length - 3}</span>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
