// Main Application Logic for StreamMax

// State
let allEvents = [];
let filteredEvents = [];
let currentFilters = {
    search: '',
    sport: 'all',
    league: null,
    liveOnly: false  // Changed to false so all events show by default
};

// DOM Elements
const searchInput = document.getElementById('searchInput');
const liveSection = document.getElementById('liveSection');
const upcomingSection = document.getElementById('upcomingSection');
const liveGrid = document.getElementById('liveGrid');
const upcomingGrid = document.getElementById('upcomingGrid');
const liveCountBadge = document.getElementById('liveCountBadge');
const upcomingCountBadge = document.getElementById('upcomingCountBadge');
const loadingState = document.getElementById('loadingState');
const errorState = document.getElementById('errorState');
const emptyState = document.getElementById('emptyState');
const eventStats = document.getElementById('eventStats');
const filterPills = document.querySelectorAll('.filter-pill');
const toggleBtns = document.querySelectorAll('.toggle-btn');
const timeDisplay = document.getElementById('lastUpdated');

// Initialize app
document.addEventListener('DOMContentLoaded', () => {
    console.log('🚀 StreamMax initializing...');

    // Set up event listeners
    setupEventListeners();

    // Load initial events
    loadEvents();

    // Set up auto-refresh (every 30 seconds)
    setInterval(loadEvents, 30000);
});

/**
 * Set up all event listeners
 */
function setupEventListeners() {
    // Search input with debounce
    let searchTimeout;
    searchInput.addEventListener('input', (e) => {
        clearTimeout(searchTimeout);
        searchTimeout = setTimeout(() => {
            currentFilters.search = e.target.value.toLowerCase();
            filterAndRenderEvents();
        }, 300);
    });

    // Sport filter pills
    filterPills.forEach(pill => {
        pill.addEventListener('click', () => {
            // Update active state
            filterPills.forEach(p => p.classList.remove('active'));
            pill.classList.add('active');

            // Update filter
            currentFilters.sport = pill.dataset.sport;
            // Reset league filter when sport changes
            currentFilters.league = null;
            renderLeagueFilters();
            filterAndRenderEvents();
        });
    });

    // View toggle buttons
    toggleBtns.forEach(btn => {
        btn.addEventListener('click', () => {
            // Update active state
            toggleBtns.forEach(b => b.classList.remove('active'));
            btn.classList.add('active');

            // Update filter
            currentFilters.liveOnly = btn.dataset.view === 'live';

            // If switching to ALL, we might want to reload or just re-render
            filterAndRenderEvents();
        });
    });

    // Close modal on escape key
    document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') {
            closeModal();
        }
    });
}

/**
 * Load events from API
 */
async function loadEvents() {
    try {
        console.log('📡 Fetching events...');

        // We fetch ALL events (including finished? maybe not by default)
        // If "Live Only" is toggled OFF, we might want finished? 
        // For now, let's stick to default (which excludes finished older than 3h)
        const data = await API.fetchEvents({
            limit: 200 // Increase limit to get more variety
        });

        console.log(`✅ Loaded ${data.events?.length || 0} events`);

        allEvents = data.events || [];

        // Extract and render filters
        renderLeagueFilters();

        filterAndRenderEvents();
        updateLastUpdated();

    } catch (error) {
        console.error('❌ Failed to load events:', error);
        showError(error.message || 'Failed to load events. Please try again.');
    }
}

/**
 * Filter events based on current filters
 */
function filterAndRenderEvents() {
    filteredEvents = allEvents.filter(event => {
        // Search filter
        if (currentFilters.search) {
            const searchLower = currentFilters.search;
            const matchesSearch =
                event.title?.toLowerCase().includes(searchLower) ||
                event.home_team?.toLowerCase().includes(searchLower) ||
                event.away_team?.toLowerCase().includes(searchLower) ||
                event.category?.name?.toLowerCase().includes(searchLower) ||
                event.category?.sport?.toLowerCase().includes(searchLower);

            if (!matchesSearch) return false;
        }

        // Sport filter
        if (currentFilters.sport !== 'all') {
            const eventSport = event.category?.sport?.toLowerCase() || '';
            if (!eventSport.includes(currentFilters.sport.toLowerCase())) {
                return false;
            }
        }

        // League filter
        if (currentFilters.league && currentFilters.league !== 'all') {
            const eventLeague = event.category?.name || '';
            if (eventLeague !== currentFilters.league) {
                return false;
            }
        }

        return true;
    });

    renderEvents();
    updateStats();
}

/**
 * Render events to the grids
 */
function renderEvents() {
    // Hide loading
    loadingState.style.display = 'none';
    errorState.style.display = 'none';

    if (filteredEvents.length === 0) {
        liveSection.style.display = 'none';
        upcomingSection.style.display = 'none';
        emptyState.style.display = 'block';
        eventStats.style.display = 'none';
        return;
    }

    // Split events
    const liveEvents = [];
    const upcomingEvents = [];
    const now = new Date();

    filteredEvents.forEach(event => {
        const eventTime = new Date(event.commence_time);

        // Logic: 
        // If currentFilters.liveOnly is TRUE, we treat "Live" as strictly live/starting soon.
        // If FALSE, we show everything.

        // Basic classification:
        // Live = Started in past (and <3h ago) OR Starts within 15 mins
        const isLiveOrstartingSoon = eventTime <= now || (eventTime - now < 15 * 60 * 1000);

        if (isLiveOrstartingSoon) {
            liveEvents.push(event);
        } else {
            upcomingEvents.push(event);
        }
    });

    // If "Live Only" mode is on, hide upcoming events completely?
    // OR just show them in the upcoming section if available?
    // The user requirement "Live / All" toggle usually means "Show only live stuff" vs "Show everything".
    if (currentFilters.liveOnly) {
        // Clear upcoming events from display list
        // But wait, renderEvents is responsible for display.
        // If liveOnly is true, we should probably EMPTY the upcomingEvents array 
        // so upcomingSection hides.
        upcomingEvents.length = 0;
    }

    // Sort: Live by start time (desc), Upcoming by start time (asc)
    liveEvents.sort((a, b) => new Date(b.commence_time) - new Date(a.commence_time));
    upcomingEvents.sort((a, b) => new Date(a.commence_time) - new Date(b.commence_time));

    // Render Live Section
    if (liveEvents.length > 0) {
        liveSection.style.display = 'block';
        liveGrid.innerHTML = '';
        liveCountBadge.textContent = liveEvents.length;
        liveEvents.forEach(event => {
            liveGrid.appendChild(createEventCard(event));
        });
    } else {
        liveSection.style.display = 'none';
    }

    // Render Upcoming Section
    if (upcomingEvents.length > 0) {
        upcomingSection.style.display = 'block';
        upcomingGrid.innerHTML = '';
        upcomingCountBadge.textContent = upcomingEvents.length;
        upcomingEvents.forEach(event => {
            upcomingGrid.appendChild(createEventCard(event));
        });
    } else {
        upcomingSection.style.display = 'none';
    }

    // Show empty state if nothing to show
    if (liveEvents.length === 0 && upcomingEvents.length === 0) {
        emptyState.style.display = 'block';
    } else {
        emptyState.style.display = 'none';
        eventStats.style.display = 'grid';
    }
}

/**
 * Extract and render league filters
 */
function renderLeagueFilters() {
    const leagueFilters = document.getElementById('leagueFilters');
    if (!leagueFilters) return;

    // Extract unique leagues based on current sport filter
    // We want leagues from ALL events that match the sport, not just filtered ones (search etc)
    const leagues = new Set();
    allEvents.forEach(event => {
        // Filter by sport if selected
        if (currentFilters.sport !== 'all') {
            const eventSport = event.category?.sport?.toLowerCase() || '';
            if (!eventSport.includes(currentFilters.sport.toLowerCase())) {
                return;
            }
        }

        if (event.category && event.category.name) {
            leagues.add(event.category.name);
        }
    });

    // Clear existing
    leagueFilters.innerHTML = '';

    // Add "All Leagues" button
    const allBtn = document.createElement('button');
    allBtn.className = `filter-pill ${!currentFilters.league || currentFilters.league === 'all' ? 'active' : ''}`;
    allBtn.dataset.league = 'all';
    allBtn.textContent = 'All Leagues';
    allBtn.addEventListener('click', () => {
        // Remove active class from all
        leagueFilters.querySelectorAll('.filter-pill').forEach(b => b.classList.remove('active'));
        allBtn.classList.add('active');

        currentFilters.league = null;
        filterAndRenderEvents();
    });
    leagueFilters.appendChild(allBtn);

    // Sort and create pills
    Array.from(leagues).sort().forEach(league => {
        const btn = document.createElement('button');
        btn.className = `filter-pill ${currentFilters.league === league ? 'active' : ''}`;
        btn.dataset.league = league;
        btn.textContent = league;

        btn.addEventListener('click', () => {
            // Remove active class from all
            leagueFilters.querySelectorAll('.filter-pill').forEach(b => b.classList.remove('active'));
            btn.classList.add('active');

            currentFilters.league = league;
            filterAndRenderEvents();
        });

        leagueFilters.appendChild(btn);
    });
}

/**
 * Update statistics display
 */
function updateStats() {
    const totalEventsDisplay = document.getElementById('totalEvents');
    const liveEventsDisplay = document.getElementById('liveEvents');
    const sportsCountDisplay = document.getElementById('sportsCount');

    // Count live events in filtered set
    const liveCount = filteredEvents.filter(event => {
        return event.commence_time && new Date(event.commence_time) <= new Date();
    }).length;

    // Count unique sports
    const uniqueSports = new Set(
        filteredEvents
            .map(e => e.category?.sport)
            .filter(Boolean)
    );

    totalEventsDisplay.textContent = filteredEvents.length;
    liveEventsDisplay.textContent = liveCount;
    sportsCountDisplay.textContent = uniqueSports.size;
}

/**
 * Show error state
 * @param {string} message - Error message
 */
function showError(message) {
    loadingState.style.display = 'none';
    liveSection.style.display = 'none';
    upcomingSection.style.display = 'none';
    emptyState.style.display = 'none';
    eventStats.style.display = 'none';
    errorState.style.display = 'block';

    document.getElementById('errorMessage').textContent = message;
}

/**
 * Update last updated timestamp
 */
function updateLastUpdated() {
    const now = new Date();
    const timeStr = now.toLocaleTimeString('en-US', {
        hour: 'numeric',
        minute: '2-digit'
    });
    timeDisplay.textContent = `Updated at ${timeStr}`;
}

// Export for debugging
window.app = {
    allEvents,
    filteredEvents,
    currentFilters,
    loadEvents,
    filterAndRenderEvents,
    renderLeagueFilters
};
